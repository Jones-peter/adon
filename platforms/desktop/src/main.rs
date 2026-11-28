#![forbid(unsafe_code)]

mod showcase;

use adon_engine::gpu::{create_instance, request_adapter, request_device, wgpu, ViewportParams, WgpuVelloBackend};
use adon_engine::{compute_layout_with_text, Color, LayoutRect, NodeId, SceneTree, TextEngine};
use showcase::{build_showcase_scene, FIRST_CARD_ID, SCROLL_GRID_ID, SUBTITLE_ID};
use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--headless-png") {
        let Some(out_path) = args.get(pos + 1) else {
            eprintln!("error: --headless-png requires an output path");
            std::process::exit(2);
        };
        if let Err(err) = run_headless_benchmark(PathBuf::from(out_path)) {
            eprintln!("headless GPU error: {err}");
            std::process::exit(1);
        }
        return;
    }

    if let Err(err) = run_windowed() {
        eprintln!("desktop window error: {err}");
        std::process::exit(1);
    }
}

fn run_headless_benchmark(out_path: PathBuf) -> Result<(), String> {
    const WIDTH: u32 = 1280;
    const HEIGHT: u32 = 800;

    let mut backend = WgpuVelloBackend::new_headless()?;
    let (gpu_name_ref, gpu_backend_ref) = backend.adapter_info();
    let gpu_name = gpu_name_ref.to_owned();
    let gpu_backend = gpu_backend_ref.to_owned();
    let gpu_summary = format!("{gpu_name} ({gpu_backend})");

    let mut text_engine = TextEngine::new();
    let tree = build_showcase_scene(WIDTH as f32, HEIGHT as f32, &gpu_summary);
    let rects =
        compute_layout_with_text(&tree, &mut text_engine, WIDTH as f32, HEIGHT as f32).map_err(|e| e.to_string())?;

    let viewport =
        ViewportParams { width: WIDTH, height: HEIGHT, scale_factor: 1.0, base_color: Color::rgb(11, 15, 25) };

    // Warmup frame (shader/pipeline/text-atlas initialization)
    let (_warm, _) = backend.render_to_rgba(&tree, &rects, &mut text_engine, viewport)?;

    const SAMPLES: u64 = 10;
    let mut total_encode_us = 0u64;
    let mut total_gpu_us = 0u64;
    let mut last_rgba = Vec::new();
    let mut last_nodes = 0usize;
    let mut last_runs = 0usize;

    for _ in 0..SAMPLES {
        let (rgba, stats) = backend.render_to_rgba(&tree, &rects, &mut text_engine, viewport)?;
        total_encode_us += stats.encode_us;
        total_gpu_us += stats.gpu_submit_us;
        last_nodes = stats.nodes_drawn;
        last_runs = stats.glyph_runs_drawn;
        last_rgba = rgba;
    }

    WgpuVelloBackend::save_png(&out_path, WIDTH, HEIGHT, &last_rgba)?;

    let avg_encode_ms = (total_encode_us as f64 / SAMPLES as f64) / 1000.0;
    let avg_gpu_ms = (total_gpu_us as f64 / SAMPLES as f64) / 1000.0;
    println!("GPU: {gpu_name}");
    println!("Backend: {gpu_backend}");
    println!("Viewport: {WIDTH}x{HEIGHT}");
    println!("Nodes: {last_nodes}");
    println!("GlyphRuns: {last_runs}");
    println!("Avg Encode ms: {avg_encode_ms:.3}");
    println!("Avg GPU Render ms: {avg_gpu_ms:.3}");
    println!("Total Frame ms: {:.3}", avg_encode_ms + avg_gpu_ms);
    println!("Saved PNG: {}", out_path.display());
    Ok(())
}

fn run_windowed() -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("failed to create event loop: {e}"))?;
    let mut app = DesktopApp::default();
    event_loop.run_app(&mut app).map_err(|e| format!("window event loop failed: {e}"))
}

#[derive(Default)]
struct DesktopApp {
    state: Option<WindowGpuState>,
}

struct WindowGpuState {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    target_texture: wgpu::Texture,
    target_view: wgpu::TextureView,
    blitter: wgpu::util::TextureBlitter,
    backend: WgpuVelloBackend,
    text_engine: TextEngine,
    tree: SceneTree,
    rects: HashMap<NodeId, LayoutRect>,
    gpu_summary: String,
    hovered_node: Option<NodeId>,
    pressed_node: Option<NodeId>,
    scroll_y: f32,
    cursor_x: f32,
    cursor_y: f32,
}

impl WindowGpuState {
    fn create_target(device: &wgpu::Device, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("adon-surface-vello-target"),
            size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    fn init(window: Arc<Window>) -> Result<Self, String> {
        let instance = create_instance();
        let surface =
            instance.create_surface(window.clone()).map_err(|e| format!("failed to create wgpu surface: {e}"))?;
        let adapter = pollster::block_on(request_adapter(&instance, Some(&surface)))?;
        let (device, queue) = pollster::block_on(request_device(&adapter))?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb() && matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| "surface reported no supported formats".to_owned())?;

        let phys = window.inner_size();
        let width = phys.width.max(1);
        let height = phys.height.max(1);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            color_space: wgpu::SurfaceColorSpace::Auto,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        let (target_texture, target_view) = Self::create_target(&device, width, height);
        let blitter = wgpu::util::TextureBlitter::new(&device, format);
        let backend = WgpuVelloBackend::new_with_device(adapter, device, queue)?;
        let (gpu_name, gpu_backend) = backend.adapter_info();
        let gpu_summary = format!("{gpu_name} ({gpu_backend})");

        let scale = window.scale_factor() as f32;
        let logical_w = (width as f32) / scale;
        let logical_h = (height as f32) / scale;

        let mut text_engine = TextEngine::new();
        let tree = build_showcase_scene(logical_w, logical_h, &gpu_summary);
        let rects =
            compute_layout_with_text(&tree, &mut text_engine, logical_w, logical_h).map_err(|e| e.to_string())?;

        Ok(Self {
            window,
            surface,
            config,
            target_texture,
            target_view,
            blitter,
            backend,
            text_engine,
            tree,
            rects,
            gpu_summary,
            hovered_node: None,
            pressed_node: None,
            scroll_y: 0.0,
            cursor_x: 0.0,
            cursor_y: 0.0,
        })
    }

    fn relayout(&mut self) {
        let scale = self.window.scale_factor() as f32;
        let logical_w = (self.config.width.max(1) as f32) / scale;
        let logical_h = (self.config.height.max(1) as f32) / scale;
        if let Some(root) = self.tree.nodes.get_mut(&showcase::ROOT_ID) {
            root.style.width = Some(logical_w);
            root.style.height = Some(logical_h);
        }
        if let Ok(rects) = compute_layout_with_text(&self.tree, &mut self.text_engine, logical_w, logical_h) {
            self.rects = rects;
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(self.backend.device(), &self.config);
        let (tex, view) = Self::create_target(self.backend.device(), width, height);
        self.target_texture = tex;
        self.target_view = view;
        self.relayout();
    }

    fn render(&mut self) {
        let scale = self.window.scale_factor();
        let (nodes, runs, encode_us) = self.backend.encode_scene(&self.tree, &self.rects, &mut self.text_engine, scale);
        if let Err(err) = self.backend.render_to_texture_view(
            &self.target_view,
            self.config.width,
            self.config.height,
            Color::rgb(11, 15, 25),
        ) {
            eprintln!("render error: {err}");
            return;
        }

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) => f,
            wgpu::CurrentSurfaceTexture::Suboptimal(f) => {
                self.surface.configure(self.backend.device(), &self.config);
                f
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(self.backend.device(), &self.config);
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return;
            }
            other => {
                eprintln!("surface acquire skipped: {other:?}");
                return;
            }
        };

        let surface_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .backend
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("adon-blit-encoder") });
        self.blitter.copy(self.backend.device(), &mut encoder, &self.target_view, &surface_view);
        self.backend.queue().submit(Some(encoder.finish()));
        self.backend.queue().present(frame);

        let _ = (nodes, runs, encode_us);
    }
}

impl ApplicationHandler for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("adon Engine Showcase · wgpu + Vello + Parley")
            .with_inner_size(LogicalSize::new(1280.0, 800.0));
        match event_loop.create_window(attrs) {
            Ok(win) => match WindowGpuState::init(Arc::new(win)) {
                Ok(state) => {
                    state.window.request_redraw();
                    self.state = Some(state);
                }
                Err(err) => {
                    eprintln!("failed to initialize GPU window: {err}");
                    event_loop.exit();
                }
            },
            Err(err) => {
                eprintln!("failed to create window: {err}");
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                state.resize(size.width, size.height);
                state.window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                state.relayout();
                state.window.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = state.window.scale_factor() as f32;
                state.cursor_x = (position.x as f32) / scale;
                state.cursor_y = (position.y as f32) / scale;
                let hit = state.tree.hit_test(&state.rects, state.cursor_x, state.cursor_y);
                if hit != state.hovered_node {
                    if let Some(prev) = state.hovered_node {
                        state.tree.set_hovered(prev, false);
                    }
                    if let Some(next) = hit {
                        state.tree.set_hovered(next, true);
                    }
                    state.hovered_node = hit;
                    state.window.request_redraw();
                }
            }
            WindowEvent::MouseInput { state: btn_state, button: MouseButton::Left, .. } => {
                let hit = state.tree.hit_test(&state.rects, state.cursor_x, state.cursor_y);
                match btn_state {
                    ElementState::Pressed => {
                        state.pressed_node = hit;
                        if let Some(id) = hit {
                            state.tree.set_pressed(id, true);
                        }
                    }
                    ElementState::Released => {
                        if let Some(prev) = state.pressed_node.take() {
                            state.tree.set_pressed(prev, false);
                            if Some(prev) == hit && prev.0 >= FIRST_CARD_ID {
                                let card_num = prev.0 - FIRST_CARD_ID + 1;
                                state.tree.set_text(
                                    SUBTITLE_ID,
                                    format!(
                                        "{} · Clicked Card #{card_num:03}! · Scroll or click another card",
                                        state.gpu_summary
                                    ),
                                );
                                state.relayout();
                            }
                        }
                    }
                }
                state.window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 48.0,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32,
                };
                state.scroll_y = (state.scroll_y - dy).clamp(0.0, 2600.0);
                state.tree.set_scroll_y(SCROLL_GRID_ID, state.scroll_y);
                state.relayout();
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                state.render();
            }
            _ => {}
        }
    }
}
