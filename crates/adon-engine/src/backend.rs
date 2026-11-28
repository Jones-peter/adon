//! GPU / surface renderer abstraction (`ADR-0009`).

use crate::layout::LayoutRect;
use crate::scene::{NodeId, SceneTree};
use std::collections::HashMap;

/// Summary returned after rendering a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderStats {
    /// Number of visible nodes processed during the frame.
    pub nodes_drawn: usize,
    /// Number of shaped glyph runs encoded.
    pub glyph_runs_drawn: usize,
    /// Number of frames rendered by this backend instance.
    pub frame_index: u64,
    /// Scene encoding duration in microseconds.
    pub encode_us: u64,
    /// GPU submit / render duration in microseconds.
    pub gpu_submit_us: u64,
}

/// Pluggable rendering backend (`wgpu`/Vello, fragment fallback, or headless test backend).
pub trait RenderBackend {
    /// Renders a laid-out [`SceneTree`] using computed node rectangles.
    fn render(&mut self, tree: &SceneTree, rects: &HashMap<NodeId, LayoutRect>) -> Result<RenderStats, String>;
}

/// Headless no-op backend used in fast non-GPU unit tests and CI without a display.
#[derive(Debug, Default)]
pub struct NullRenderBackend {
    frames: u64,
}

impl RenderBackend for NullRenderBackend {
    fn render(&mut self, tree: &SceneTree, rects: &HashMap<NodeId, LayoutRect>) -> Result<RenderStats, String> {
        self.frames += 1;
        let nodes_drawn = tree.nodes.values().filter(|n| n.visible && rects.contains_key(&n.id)).count();
        Ok(RenderStats { nodes_drawn, frame_index: self.frames, ..RenderStats::default() })
    }
}
