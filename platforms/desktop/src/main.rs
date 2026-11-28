#![forbid(unsafe_code)]

mod showcase;

use adon_engine::gpu::{create_instance, request_adapter, request_device, wgpu, ViewportParams, WgpuVelloBackend};
use adon_engine::{Animator, Background, Color, LayoutCache, LayoutRect, NodeId, SceneTree, TextEngine};
use adon_runtime::{apply_patches_to_tree, LiveAppSession, UiEvent};
use showcase::{build_showcase_scene, FIRST_CARD_ID, SCROLL_GRID_ID, SUBTITLE_ID};
use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

#[derive(Debug, Clone, Copy)]
enum HostEvent {
    PythonPatchesReady,
}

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

    if let Some(pos) = args.iter().position(|a| a == "--headless-app-png") {
        let Some(project_dir) = args.get(pos + 1) else {
            eprintln!("error: --headless-app-png requires <project_dir> <out.png>");
            std::process::exit(2);
        };
        let Some(out_path) = args.get(pos + 2) else {
            eprintln!("error: --headless-app-png requires <out.png>");
            std::process::exit(2);
        };
        let tap_widget = args.iter().position(|a| a == "--tap").and_then(|i| args.get(i + 1)).cloned();
        if let Err(err) = run_headless_app_png(Path::new(project_dir), Path::new(out_path), tap_widget.as_deref()) {
            eprintln!("headless app GPU error: {err}");
            std::process::exit(1);
        }
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--bench-busy-python") {
        let Some(project_dir) = args.get(pos + 1) else {
            eprintln!("error: --bench-busy-python requires <project_dir>");
            std::process::exit(2);
        };
        if let Err(err) = run_busy_python_benchmark(Path::new(project_dir)) {
            eprintln!("busy-python benchmark error: {err}");
            std::process::exit(1);
        }
        return;
    }

    let app_dir = args.iter().position(|a| a == "--app").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    if let Err(err) = run_windowed(app_dir) {
        eprintln!("desktop window error: {err}");
        std::process::exit(1);
    }
}

fn tree_base_color(tree: &SceneTree) -> Color {
    if let Some(root_id) = tree.root {
        if let Some(root) = tree.nodes.get(&root_id) {
            if let Some(Background::Solid(c)) = root.paint.background {
                return c;
            }
        }
    }
    Color::rgb(11, 15, 25)
}

fn set_root_viewport(tree: &mut SceneTree, width: f32, height: f32) {
    if let Some(root_id) = tree.root {
        if let Some(root) = tree.nodes.get_mut(&root_id) {
            if root.style.width != Some(width) || root.style.height != Some(height) {
                root.style.width = Some(width);
                root.style.height = Some(height);
                tree.layout_dirty = true;
                tree.dirty = true;
                tree.layout_version = tree.layout_version.wrapping_add(1);
                tree.version = tree.version.wrapping_add(1);
            }
        }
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
    let mut layout_cache = LayoutCache::new();
    let tree = build_showcase_scene(WIDTH as f32, HEIGHT as f32, &gpu_summary);
    let rects =
        layout_cache.compute(&tree, &mut text_engine, WIDTH as f32, HEIGHT as f32).map_err(|e| e.to_string())?.clone();

    let viewport =
        ViewportParams { width: WIDTH, height: HEIGHT, scale_factor: 1.0, base_color: Color::rgb(11, 15, 25) };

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

fn run_headless_app_png(project_dir: &Path, out_path: &Path, tap_widget: Option<&str>) -> Result<(), String> {
    const WIDTH: u32 = 800;
    const HEIGHT: u32 = 600;

    let mut session = LiveAppSession::start(project_dir, "index", None).map_err(|e| e.to_string())?;
    let mut tree = session.initial_scene();
    set_root_viewport(&mut tree, WIDTH as f32, HEIGHT as f32);

    let init_patches = session.wait_for_patches(Duration::from_secs(3));
    apply_patches_to_tree(init_patches, &mut tree);

    let mut tap_latency_ms = None;
    if let Some(widget_id) = tap_widget {
        let target_id = tree.node_by_widget_id(widget_id).ok_or_else(|| format!("unknown widget id `{widget_id}`"))?;
        let t0 = Instant::now();
        session.send_event(UiEvent::Tap { id: target_id });
        let patches = session.wait_for_patches(Duration::from_secs(3));
        tap_latency_ms = Some(t0.elapsed().as_secs_f64() * 1000.0);
        if patches.is_empty() {
            return Err(format!("timed out waiting for patch after tapping `{widget_id}`"));
        }
        apply_patches_to_tree(patches, &mut tree);
    }

    let mut backend = WgpuVelloBackend::new_headless()?;
    let (gpu_name_ref, gpu_backend_ref) = backend.adapter_info();
    let gpu_name = gpu_name_ref.to_owned();
    let gpu_backend = gpu_backend_ref.to_owned();
    let mut text_engine = TextEngine::new();
    let mut layout_cache = LayoutCache::new();
    let rects =
        layout_cache.compute(&tree, &mut text_engine, WIDTH as f32, HEIGHT as f32).map_err(|e| e.to_string())?;

    let viewport =
        ViewportParams { width: WIDTH, height: HEIGHT, scale_factor: 1.0, base_color: tree_base_color(&tree) };
    let (rgba, stats) = backend.render_to_rgba(&tree, rects, &mut text_engine, viewport)?;
    WgpuVelloBackend::save_png(out_path, WIDTH, HEIGHT, &rgba)?;

    println!("App: {}", session.compiled.title);
    println!("GPU: {gpu_name} ({gpu_backend})");
    println!("NodesDrawn: {}", stats.nodes_drawn);
    println!("GlyphRuns: {}", stats.glyph_runs_drawn);
    if let Some(ms) = tap_latency_ms {
        println!("Tap Patch Latency ms: {ms:.3}");
    }
    if let Some(lbl_id) = tree.node_by_widget_id("count_label") {
        println!("count_label: {}", tree.nodes[&lbl_id].text);
    }
    println!("Encode ms: {:.3}", stats.encode_us as f64 / 1000.0);
    println!("GPU Render ms: {:.3}", stats.gpu_submit_us as f64 / 1000.0);
    println!("Saved PNG: {}", out_path.display());

    session.shutdown();
    Ok(())
}

fn run_busy_python_benchmark(project_dir: &Path) -> Result<(), String> {
    const WIDTH: u32 = 1280;
    const HEIGHT: u32 = 800;

    let mut session = LiveAppSession::start(project_dir, "index", None).map_err(|e| e.to_string())?;
    let mut tree = session.initial_scene();
    set_root_viewport(&mut tree, WIDTH as f32, HEIGHT as f32);

    let init_patches = session.wait_for_patches(Duration::from_secs(3));
    apply_patches_to_tree(init_patches, &mut tree);

    let inc_btn = tree.node_by_widget_id("inc_btn").ok_or("missing inc_btn")?;
    let work_btn = tree.node_by_widget_id("work_btn").ok_or("missing work_btn")?;
    let storm_btn = tree.node_by_widget_id("storm_btn").ok_or("missing storm_btn")?;
    let pulse_box = tree.node_by_widget_id("pulse_box").ok_or("missing pulse_box")?;
    let count_label = tree.node_by_widget_id("count_label").ok_or("missing count_label")?;

    // 1. Measure warm tap patch latency over 5 interactive taps.
    let mut tap_latencies_ms = Vec::with_capacity(5);
    for _ in 0..5 {
        let t0 = Instant::now();
        session.send_event(UiEvent::Tap { id: inc_btn });
        let patches = session.wait_for_patches(Duration::from_secs(2));
        tap_latencies_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        apply_patches_to_tree(patches, &mut tree);
    }

    // 2. Measure 1000-mutation patch-storm coalescing across the live PyO3 bridge.
    let t_storm = Instant::now();
    session.send_event(UiEvent::Tap { id: storm_btn });
    let storm_patches = session.wait_for_patches(Duration::from_secs(2));
    let storm_latency_ms = t_storm.elapsed().as_secs_f64() * 1000.0;
    let storm_coalesced = storm_patches.len();
    apply_patches_to_tree(storm_patches, &mut tree);

    // 3. Trigger heavy CPU work in Python off-loop AND render 120 continuous animated GPU frames.
    let mut backend = WgpuVelloBackend::new_headless()?;
    let (gpu_name_ref, gpu_backend_ref) = backend.adapter_info();
    let gpu_name = gpu_name_ref.to_owned();
    let gpu_backend = gpu_backend_ref.to_owned();
    let mut text_engine = TextEngine::new();
    let mut layout_cache = LayoutCache::new();
    let mut animator = Animator::new();
    let base_color = tree_base_color(&tree);

    // Warmup GPU shaders.
    {
        let rects =
            layout_cache.compute(&tree, &mut text_engine, WIDTH as f32, HEIGHT as f32).map_err(|e| e.to_string())?;
        let vp = ViewportParams { width: WIDTH, height: HEIGHT, scale_factor: 1.0, base_color };
        let _ = backend.render_to_rgba(&tree, rects, &mut text_engine, vp)?;
    }

    session.send_event(UiEvent::Tap { id: work_btn });

    const FRAMES: usize = 120;
    let mut frame_times_ms = Vec::with_capacity(FRAMES);
    let mut dropped_frames = 0usize;
    let mut offscreen_tex_ready = false;
    let mut render_tex = None;
    let mut render_view = None;

    for frame_idx in 0..FRAMES {
        let frame_start = Instant::now();
        if frame_idx % 20 == 0 {
            session.send_event(UiEvent::Tap { id: inc_btn });
        }

        // Drain patches from Python without blocking!
        let _ = session.apply_pending_patches(&mut tree);

        // Animate pulse card smoothly via Rust Animator (paint-only, zero relayout!).
        let (_updates, pulse) = animator.tick(1.0 / 120.0);
        tree.set_opacity(pulse_box, 0.45 + pulse * 0.55);

        let rects =
            layout_cache.compute(&tree, &mut text_engine, WIDTH as f32, HEIGHT as f32).map_err(|e| e.to_string())?;
        let _ = backend.encode_scene(&tree, rects, &mut text_engine, 1.0);

        if !offscreen_tex_ready {
            let (tex, view) = WindowGpuState::create_target(backend.device(), WIDTH, HEIGHT);
            render_tex = Some(tex);
            render_view = Some(view);
            offscreen_tex_ready = true;
        }
        let view_ref = render_view.as_ref().expect("render target view");
        backend.render_to_texture_view(view_ref, WIDTH, HEIGHT, base_color)?;

        let frame_ms = frame_start.elapsed().as_secs_f64() * 1000.0;
        if frame_ms > 16.67 {
            dropped_frames += 1;
        }
        frame_times_ms.push(frame_ms);
    }
    drop(render_tex);

    // Wait briefly for heavy Python worker completion if still finishing.
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        let more = session.wait_for_patches(Duration::from_millis(25));
        if more.is_empty()
            && tree.node_by_widget_id("status_label").is_some_and(|id| tree.nodes[&id].text.contains("Done"))
        {
            break;
        }
        apply_patches_to_tree(more, &mut tree);
    }

    frame_times_ms.sort_by(|a, b| a.total_cmp(b));
    let avg_frame_ms = frame_times_ms.iter().sum::<f64>() / frame_times_ms.len() as f64;
    let p95_frame_ms = frame_times_ms[((frame_times_ms.len() as f64 * 0.95) as usize).min(frame_times_ms.len() - 1)];
    let max_frame_ms = *frame_times_ms.last().unwrap_or(&0.0);
    let avg_tap_ms = tap_latencies_ms.iter().sum::<f64>() / tap_latencies_ms.len() as f64;
    let max_tap_ms = tap_latencies_ms.iter().copied().fold(0.0f64, f64::max);

    println!("Benchmark: counter-busy-python");
    println!("GPU: {gpu_name} ({gpu_backend})");
    println!("Warm Tap Patch Latency avg/max ms: {avg_tap_ms:.3} / {max_tap_ms:.3}");
    println!("Patch Storm (1000 mutations -> coalesced): {storm_coalesced} patches in {storm_latency_ms:.3} ms");
    println!("Busy-Python GPU Frames ({FRAMES} frames) avg/p95/max ms: {avg_frame_ms:.3} / {p95_frame_ms:.3} / {max_frame_ms:.3}");
    println!("Dropped Frames (>16.67ms): {dropped_frames}");
    println!("Layout Cache Hits / Misses: {} / {}", layout_cache.hits, layout_cache.misses);
    println!("Final count_label: {}", tree.nodes[&count_label].text);
    if let Some(status_id) = tree.node_by_widget_id("status_label") {
        println!("Final status_label: {}", tree.nodes[&status_id].text);
    }

    session.shutdown();
    Ok(())
}

fn run_windowed(app_dir: Option<PathBuf>) -> Result<(), String> {
    let event_loop =
        EventLoop::<HostEvent>::with_user_event().build().map_err(|e| format!("failed to create event loop: {e}"))?;
    let proxy = event_loop.create_proxy();
    let mut app = DesktopApp::new(app_dir, proxy);
    event_loop.run_app(&mut app).map_err(|e| format!("window event loop failed: {e}"))
}

struct DesktopApp {
    app_dir: Option<PathBuf>,
    proxy: EventLoopProxy<HostEvent>,
    state: Option<WindowGpuState>,
}

impl DesktopApp {
    fn new(app_dir: Option<PathBuf>, proxy: EventLoopProxy<HostEvent>) -> Self {
        Self { app_dir, proxy, state: None }
    }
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
    layout_cache: LayoutCache,
    tree: SceneTree,
    rects: HashMap<NodeId, LayoutRect>,
    gpu_summary: String,
    session: Option<LiveAppSession>,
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

    fn init(window: Arc<Window>, app_dir: Option<&Path>, proxy: EventLoopProxy<HostEvent>) -> Result<Self, String> {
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
        let mut layout_cache = LayoutCache::new();

        let (mut tree, session) = if let Some(dir) = app_dir {
            let wake = Arc::new(move || {
                let _ = proxy.send_event(HostEvent::PythonPatchesReady);
            });
            let sess = LiveAppSession::start(dir, "index", Some(wake)).map_err(|e| e.to_string())?;
            let mut t = sess.initial_scene();
            set_root_viewport(&mut t, logical_w, logical_h);
            let init = sess.wait_for_patches(Duration::from_millis(500));
            apply_patches_to_tree(init, &mut t);
            window.set_title(&format!("{} · adon GPU Runtime", sess.compiled.title));
            (t, Some(sess))
        } else {
            (build_showcase_scene(logical_w, logical_h, &gpu_summary), None)
        };

        set_root_viewport(&mut tree, logical_w, logical_h);
        let rects =
            layout_cache.compute(&tree, &mut text_engine, logical_w, logical_h).map_err(|e| e.to_string())?.clone();

        Ok(Self {
            window,
            surface,
            config,
            target_texture,
            target_view,
            blitter,
            backend,
            text_engine,
            layout_cache,
            tree,
            rects,
            gpu_summary,
            session,
            hovered_node: None,
            pressed_node: None,
            scroll_y: 0.0,
            cursor_x: 0.0,
            cursor_y: 0.0,
        })
    }

    fn drain_python_patches(&mut self) -> bool {
        let Some(sess) = &self.session else {
            return false;
        };
        let patches = sess.drain_patches();
        if patches.is_empty() {
            return false;
        }
        apply_patches_to_tree(patches, &mut self.tree);
        self.relayout();
        true
    }

    fn relayout(&mut self) {
        let scale = self.window.scale_factor() as f32;
        let logical_w = (self.config.width.max(1) as f32) / scale;
        let logical_h = (self.config.height.max(1) as f32) / scale;
        set_root_viewport(&mut self.tree, logical_w, logical_h);
        if let Ok(rects) = self.layout_cache.compute(&self.tree, &mut self.text_engine, logical_w, logical_h) {
            self.rects = rects.clone();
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
        self.drain_python_patches();
        let scale = self.window.scale_factor();
        let (nodes, runs, encode_us) = self.backend.encode_scene(&self.tree, &self.rects, &mut self.text_engine, scale);
        let base_color = tree_base_color(&self.tree);
        if let Err(err) =
            self.backend.render_to_texture_view(&self.target_view, self.config.width, self.config.height, base_color)
        {
            eprintln!("render error: {err}");
            return;
        }

        let (frame, reconfigure_after) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) => (f, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(f) => (f, true),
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
        if reconfigure_after {
            self.surface.configure(self.backend.device(), &self.config);
        }

        let _ = (nodes, runs, encode_us);
    }
}

impl ApplicationHandler<HostEvent> for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("adon Engine Showcase · wgpu + Vello + Parley")
            .with_inner_size(LogicalSize::new(1280.0, 800.0));
        match event_loop.create_window(attrs) {
            Ok(win) => match WindowGpuState::init(Arc::new(win), self.app_dir.as_deref(), self.proxy.clone()) {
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

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: HostEvent) {
        if let (Some(state), HostEvent::PythonPatchesReady) = (self.state.as_mut(), event) {
            if state.drain_python_patches() {
                state.window.request_redraw();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => {
                if let Some(mut sess) = state.session.take() {
                    sess.shutdown();
                }
                event_loop.exit();
            }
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
                            if Some(prev) == hit {
                                if let Some(sess) = &state.session {
                                    sess.send_event(UiEvent::Tap { id: prev });
                                } else if prev.0 >= FIRST_CARD_ID {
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
                }
                state.window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 48.0,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32,
                };
                state.scroll_y = (state.scroll_y - dy).clamp(0.0, 2600.0);
                if state.session.is_none() {
                    state.tree.set_scroll_y(SCROLL_GRID_ID, state.scroll_y);
                    state.relayout();
                    state.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                state.render();
            }
            _ => {}
        }
    }
}
