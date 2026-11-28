//! Pure-Rust `wgpu` + `Vello` GPU rendering backend (`ADR-0009`).

use crate::backend::{RenderBackend, RenderStats};
use crate::layout::LayoutRect;
use crate::scene::{Background, Color, NodeId, SceneTree};
use crate::text::TextEngine;
use parley::PositionedLayoutItem;
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;
use vello::kurbo::{Affine, Rect, RoundedRect, Stroke};
use vello::peniko::{self, Fill};
pub use vello::wgpu;
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};

/// Viewport configuration for offscreen GPU rendering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportParams {
    /// Physical target width in pixels.
    pub width: u32,
    /// Physical target height in pixels.
    pub height: u32,
    /// Display DPI scale factor.
    pub scale_factor: f64,
    /// Clear / base background color.
    pub base_color: Color,
}

/// Production GPU backend rendering `SceneTree` and shaped `Parley` text via `wgpu` + `Vello`.
pub struct WgpuVelloBackend {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_name: String,
    adapter_backend: String,
    renderer: Renderer,
    scene: Scene,
    offscreen_tex: Option<OffscreenTarget>,
    frames: u64,
}

struct OffscreenTarget {
    width: u32,
    height: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

/// Creates a `wgpu::Instance` configured from environment or platform defaults.
#[must_use]
pub fn create_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        display: None,
        backends: wgpu::Backends::from_env().unwrap_or_default(),
        flags: wgpu::InstanceFlags::from_build_config().with_env(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        backend_options: wgpu::BackendOptions::from_env_or_default(),
    })
}

impl WgpuVelloBackend {
    /// Initializes a headless `wgpu` + `Vello` renderer (hardware GPU preferred, software fallback supported).
    pub fn new_headless() -> Result<Self, String> {
        let instance = create_instance();
        let adapter = pollster::block_on(request_adapter(&instance, None))?;
        let (device, queue) = pollster::block_on(request_device(&adapter))?;
        Self::new_with_device(adapter, device, queue)
    }

    /// Wraps an already-negotiated `wgpu` adapter, device, and queue (e.g. shared with a `winit` surface).
    pub fn new_with_device(adapter: wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue) -> Result<Self, String> {
        let info = adapter.get_info();
        let renderer = Renderer::new(
            &device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: AaSupport::area_only(),
                num_init_threads: None,
                pipeline_cache: None,
            },
        )
        .map_err(|e| format!("failed to initialize Vello renderer: {e}"))?;

        Ok(Self {
            device,
            queue,
            adapter_name: info.name,
            adapter_backend: format!("{:?}", info.backend),
            renderer,
            scene: Scene::new(),
            offscreen_tex: None,
            frames: 0,
        })
    }

    /// Returns `(adapter_name, backend_name)`.
    #[must_use]
    pub fn adapter_info(&self) -> (&str, &str) {
        (&self.adapter_name, &self.adapter_backend)
    }

    /// Borrows the underlying `wgpu::Device`.
    #[must_use]
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Borrows the underlying `wgpu::Queue`.
    #[must_use]
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Encodes the retained `SceneTree`, boxes, gradients, shadows, borders, clips, and shaped text.
    pub fn encode_scene(
        &mut self,
        tree: &SceneTree,
        rects: &HashMap<NodeId, LayoutRect>,
        text_engine: &mut TextEngine,
        scale_factor: f64,
    ) -> (usize, usize, u64) {
        let t0 = Instant::now();
        self.scene.reset();
        let mut nodes_drawn = 0usize;
        let mut glyph_runs_drawn = 0usize;

        if let Some(root) = tree.root {
            let xf = Affine::scale(scale_factor);
            encode_node(&mut self.scene, tree, root, rects, text_engine, xf, &mut nodes_drawn, &mut glyph_runs_drawn);
        }
        (nodes_drawn, glyph_runs_drawn, t0.elapsed().as_micros() as u64)
    }

    /// Renders the currently encoded scene into an `Rgba8Unorm` `STORAGE_BINDING` texture view.
    pub fn render_to_texture_view(
        &mut self,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        base_color: Color,
    ) -> Result<u64, String> {
        let t0 = Instant::now();
        self.frames += 1;
        let params = RenderParams {
            base_color: to_peniko_color(base_color),
            width: width.max(1),
            height: height.max(1),
            antialiasing_method: AaConfig::Area,
        };
        self.renderer
            .render_to_texture(&self.device, &self.queue, &self.scene, target_view, &params)
            .map_err(|e| format!("Vello render_to_texture failed: {e}"))?;
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        Ok(t0.elapsed().as_micros() as u64)
    }

    /// Encodes, renders offscreen, and reads back tight `RGBA8` pixels.
    pub fn render_to_rgba(
        &mut self,
        tree: &SceneTree,
        rects: &HashMap<NodeId, LayoutRect>,
        text_engine: &mut TextEngine,
        viewport: ViewportParams,
    ) -> Result<(Vec<u8>, RenderStats), String> {
        let w = viewport.width.max(1);
        let h = viewport.height.max(1);
        self.ensure_offscreen_target(w, h);

        let (nodes_drawn, glyph_runs_drawn, encode_us) =
            self.encode_scene(tree, rects, text_engine, viewport.scale_factor);

        let view = self.offscreen_tex.as_ref().expect("offscreen texture ensured").view.clone();
        let gpu_submit_us = self.render_to_texture_view(&view, w, h, viewport.base_color)?;
        let rgba = self.readback_offscreen_rgba(w, h)?;

        let stats = RenderStats { nodes_drawn, glyph_runs_drawn, frame_index: self.frames, encode_us, gpu_submit_us };
        Ok((rgba, stats))
    }

    /// Writes tight `RGBA8` pixels to a PNG file.
    pub fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| format!("failed to create PNG dir: {e}"))?;
            }
        }
        let file = std::fs::File::create(path).map_err(|e| format!("failed to create `{}`: {e}", path.display()))?;
        let writer = std::io::BufWriter::new(file);
        let mut encoder = png::Encoder::new(writer, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut png_writer = encoder.write_header().map_err(|e| format!("PNG header error: {e}"))?;
        png_writer.write_image_data(rgba).map_err(|e| format!("PNG write error: {e}"))
    }

    fn ensure_offscreen_target(&mut self, width: u32, height: u32) {
        let needs_new = self.offscreen_tex.as_ref().is_none_or(|t| t.width != width || t.height != height);
        if !needs_new {
            return;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("adon-offscreen-rgba"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.offscreen_tex = Some(OffscreenTarget { width, height, texture, view });
    }

    fn readback_offscreen_rgba(&self, width: u32, height: u32) -> Result<Vec<u8>, String> {
        let target = self.offscreen_tex.as_ref().ok_or_else(|| "missing offscreen target".to_owned())?;
        let unpadded = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded = unpadded.div_ceil(align) * align;
        let buffer_size = u64::from(padded) * u64::from(height);

        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("adon-readback-staging"),
            size: buffer_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("adon-readback-encoder") });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|e| format!("GPU readback channel failed: {e}"))?
            .map_err(|e| format!("GPU readback map failed: {e}"))?;

        let mapped = slice.get_mapped_range().map_err(|e| format!("GPU buffer map view error: {e}"))?;
        let mut pixels = Vec::with_capacity((unpadded * height) as usize);
        for row in mapped.chunks_exact(padded as usize) {
            pixels.extend_from_slice(&row[..unpadded as usize]);
        }
        drop(mapped);
        staging.unmap();
        Ok(pixels)
    }
}

impl RenderBackend for WgpuVelloBackend {
    fn render(&mut self, tree: &SceneTree, rects: &HashMap<NodeId, LayoutRect>) -> Result<RenderStats, String> {
        let mut text_engine = TextEngine::new();
        let (w, h) = tree
            .root
            .and_then(|r| rects.get(&r))
            .map_or((640, 360), |r| (r.width.max(1.0) as u32, r.height.max(1.0) as u32));
        let (_rgba, stats) = self.render_to_rgba(
            tree,
            rects,
            &mut text_engine,
            ViewportParams { width: w, height: h, scale_factor: 1.0, base_color: Color::rgb(15, 23, 42) },
        )?;
        Ok(stats)
    }
}

/// Negotiates a compatible `wgpu::Adapter` (hardware first, software fallback second).
pub async fn request_adapter(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, String> {
    if let Ok(adapter) = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await
    {
        return Ok(adapter);
    }

    instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface,
            force_fallback_adapter: true,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| format!("no compatible wgpu adapter found: {e}"))
}

/// Opens a `wgpu::Device` + `wgpu::Queue` with required Vello limits/features.
pub async fn request_device(adapter: &wgpu::Adapter) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let maybe_features = wgpu::Features::CLEAR_TEXTURE | wgpu::Features::PIPELINE_CACHE;
    adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("adon-wgpu-device"),
            required_features: adapter.features() & maybe_features,
            required_limits: wgpu::Limits::default(),
            ..Default::default()
        })
        .await
        .map_err(|e| format!("failed to request wgpu device: {e}"))
}

fn to_peniko_color(c: Color) -> peniko::Color {
    peniko::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

fn apply_opacity(c: Color, opacity: f32) -> Color {
    let factor = opacity.clamp(0.0, 1.0);
    let alpha = (f32::from(c.a) * factor).round().clamp(0.0, 255.0) as u8;
    Color::rgba(c.r, c.g, c.b, alpha)
}

fn modulate_color(c: Color, delta: i16) -> Color {
    let clamp = |v: u8| -> u8 { (i16::from(v) + delta).clamp(0, 255) as u8 };
    Color::rgba(clamp(c.r), clamp(c.g), clamp(c.b), c.a)
}

#[allow(clippy::too_many_arguments)]
fn encode_node(
    scene: &mut Scene,
    tree: &SceneTree,
    id: NodeId,
    rects: &HashMap<NodeId, LayoutRect>,
    text_engine: &mut TextEngine,
    xf: Affine,
    nodes_drawn: &mut usize,
    glyph_runs_drawn: &mut usize,
) {
    let Some(node) = tree.nodes.get(&id) else {
        return;
    };
    if !node.visible || node.opacity <= 0.001 {
        return;
    }
    let Some(rect_box) = rects.get(&id) else {
        return;
    };
    *nodes_drawn += 1;

    let effective_opacity = if node.enabled { node.opacity } else { node.opacity * 0.55 };

    let r = Rect::new(
        f64::from(rect_box.x),
        f64::from(rect_box.y),
        f64::from(rect_box.x + rect_box.width),
        f64::from(rect_box.y + rect_box.height),
    );
    let radius = f64::from(node.paint.border_radius);
    let rounded = RoundedRect::from_rect(r, radius);

    if let Some(shadow) = node.paint.shadow {
        let shadow_rect = Rect::new(
            r.x0 + f64::from(shadow.offset_x),
            r.y0 + f64::from(shadow.offset_y),
            r.x1 + f64::from(shadow.offset_x),
            r.y1 + f64::from(shadow.offset_y),
        );
        scene.draw_blurred_rounded_rect(
            xf,
            shadow_rect,
            to_peniko_color(apply_opacity(shadow.color, effective_opacity)),
            radius,
            f64::from(shadow.blur_radius),
        );
    }

    let state_delta = if !node.enabled {
        0
    } else if node.pressed {
        -18
    } else if node.hovered {
        14
    } else {
        0
    };

    if let Some(bg) = node.paint.background {
        match bg {
            Background::Solid(c) => {
                let fill_c = apply_opacity(modulate_color(c, state_delta), effective_opacity);
                scene.fill(Fill::NonZero, xf, to_peniko_color(fill_c), None, &rounded);
            }
            Background::LinearGradient(g) => {
                let rad = f64::from(g.angle_deg).to_radians();
                let dx = rad.cos();
                let dy = rad.sin();
                let center = r.center();
                let half_span = (r.width().abs() * dx.abs() + r.height().abs() * dy.abs()) * 0.5;
                let p0 = (center.x - dx * half_span, center.y - dy * half_span);
                let p1 = (center.x + dx * half_span, center.y + dy * half_span);
                let grad = peniko::Gradient::new_linear(p0, p1).with_stops([
                    to_peniko_color(apply_opacity(modulate_color(g.start, state_delta), effective_opacity)),
                    to_peniko_color(apply_opacity(modulate_color(g.end, state_delta), effective_opacity)),
                ]);
                scene.fill(Fill::NonZero, xf, &grad, None, &rounded);
            }
        }
    }

    if node.paint.border_width > 0.0 {
        let border_col = node.paint.border_color.unwrap_or_else(|| Color::rgba(148, 163, 184, 120));
        let final_border =
            if node.enabled && node.hovered && node.interactive { Color::rgb(129, 140, 248) } else { border_col };
        let stroke = Stroke::new(f64::from(node.paint.border_width));
        scene.stroke(&stroke, xf, to_peniko_color(apply_opacity(final_border, effective_opacity)), None, &rounded);
    }

    if node.style.overflow_clip {
        scene.push_clip_layer(Fill::NonZero, xf, &rounded);
    }

    if !node.text.is_empty() {
        let avail_w = (rect_box.width - node.style.padding * 2.0).max(1.0);
        let text_color = apply_opacity(node.paint.text_color, effective_opacity);
        let layout = text_engine.shape_and_cache(
            &node.text,
            node.paint.font_size,
            node.paint.font_weight,
            Some(avail_w),
            text_color,
        );
        let (text_x, text_y) = if node.tag == "Button" {
            let content_w = layout.width().max(1.0);
            let content_h = layout.height().max(1.0);
            let cx = f64::from(rect_box.x) + (f64::from(rect_box.width) - f64::from(content_w)) * 0.5;
            let cy = f64::from(rect_box.y) + (f64::from(rect_box.height) - f64::from(content_h)) * 0.5;
            (cx.max(f64::from(rect_box.x)), cy.max(f64::from(rect_box.y)))
        } else {
            (f64::from(rect_box.x + node.style.padding), f64::from(rect_box.y + node.style.padding))
        };

        for line in layout.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };
                *glyph_runs_drawn += 1;
                let run = glyph_run.run();
                let font = run.font();
                let font_size = run.font_size();
                let coords: Vec<i16> = run.normalized_coords().iter().map(|c| c.to_bits()).collect();
                let brush = to_peniko_color(Color {
                    r: glyph_run.style().brush[0],
                    g: glyph_run.style().brush[1],
                    b: glyph_run.style().brush[2],
                    a: glyph_run.style().brush[3],
                });

                let mut gx = glyph_run.offset();
                let gy = glyph_run.baseline();
                let glyphs = glyph_run.glyphs().map(|g| {
                    let out = vello::Glyph { id: g.id, x: gx + g.x, y: gy - g.y };
                    gx += g.advance;
                    out
                });

                scene
                    .draw_glyphs(font)
                    .font_size(font_size)
                    .transform(xf * Affine::translate((text_x, text_y)))
                    .normalized_coords(&coords)
                    .brush(brush)
                    .draw(Fill::NonZero, glyphs);
            }
        }
    }

    for &child in &node.children {
        encode_node(scene, tree, child, rects, text_engine, xf, nodes_drawn, glyph_runs_drawn);
    }

    if node.style.overflow_clip {
        scene.pop_layer();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::compute_layout_with_text;
    use crate::scene::{BoxStyle, FlexDirection, LinearGradient, PaintStyle, SceneNode, Shadow};
    use std::collections::HashSet;

    #[test]
    fn renders_rounded_cards_gradient_and_tamil_latin_text_to_rgba() {
        let mut backend = match WgpuVelloBackend::new_headless() {
            Ok(b) => b,
            Err(err) if std::env::var_os("CI").is_some() => {
                eprintln!("skipping GPU render assertion on headless CI without compute GPU: {err}");
                return;
            }
            Err(err) => panic!("initialize wgpu/Vello: {err}"),
        };
        let mut text_engine = TextEngine::new();
        let mut tree = SceneTree::new();

        let mut root = SceneNode::new(NodeId(1), "Column");
        root.style = BoxStyle {
            width: Some(640.0),
            height: Some(360.0),
            padding: 20.0,
            gap: 16.0,
            direction: FlexDirection::Column,
            ..BoxStyle::default()
        };
        root.paint.background = Some(Background::Solid(Color::rgb(15, 23, 42)));
        root.children = vec![NodeId(2), NodeId(3)];

        let mut header = SceneNode::new(NodeId(2), "Card");
        header.style = BoxStyle { width: Some(600.0), height: Some(80.0), padding: 16.0, ..BoxStyle::default() };
        header.paint = PaintStyle {
            background: Some(Background::LinearGradient(LinearGradient {
                start: Color::rgb(79, 70, 229),
                end: Color::rgb(14, 165, 233),
                angle_deg: 20.0,
            })),
            border_radius: 16.0,
            shadow: Some(Shadow { offset_x: 0.0, offset_y: 6.0, blur_radius: 10.0, color: Color::rgba(0, 0, 0, 120) }),
            text_color: Color::WHITE,
            font_size: 24.0,
            font_weight: 700.0,
            ..PaintStyle::default()
        };
        header.text = "adon Engine · வணக்கம் adon!".to_owned();

        let mut card = SceneNode::new(NodeId(3), "Card");
        card.style = BoxStyle { width: Some(600.0), height: Some(100.0), padding: 16.0, ..BoxStyle::default() };
        card.paint = PaintStyle {
            background: Some(Background::Solid(Color::rgb(30, 41, 59))),
            border_color: Some(Color::rgb(99, 102, 241)),
            border_width: 2.0,
            border_radius: 14.0,
            text_color: Color::rgb(226, 232, 240),
            font_size: 16.0,
            ..PaintStyle::default()
        };
        card.text = "Pure Rust wgpu + Vello + Parley · مرحبا 🚀".to_owned();

        tree.insert(root);
        tree.insert(header);
        tree.insert(card);

        let rects = compute_layout_with_text(&tree, &mut text_engine, 640.0, 360.0).unwrap();
        let (rgba, stats) = backend
            .render_to_rgba(
                &tree,
                &rects,
                &mut text_engine,
                ViewportParams { width: 640, height: 360, scale_factor: 1.0, base_color: Color::rgb(15, 23, 42) },
            )
            .expect("render offscreen frame");

        assert_eq!(rgba.len(), 640 * 360 * 4);
        assert_eq!(stats.nodes_drawn, 3);
        assert!(stats.glyph_runs_drawn > 0, "expected shaped glyph runs");

        let mut unique_colors = HashSet::new();
        let mut non_bg_pixels = 0usize;
        for px in rgba.chunks_exact(4) {
            let color = [px[0], px[1], px[2], px[3]];
            unique_colors.insert(color);
            if color != [15, 23, 42, 255] {
                non_bg_pixels += 1;
            }
        }
        assert!(non_bg_pixels > 10_000, "expected rich rendered scene");
        assert!(unique_colors.len() > 30, "expected antialiased gradient & text colors");
    }
}
