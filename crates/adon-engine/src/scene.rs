//! Retained scene tree and hybrid component rendering modes (`ADR-0007`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Stable identifier for a node in a [`SceneTree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u64);

/// Hybrid rendering mode declared per component (`ADR-0007`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RenderMode {
    /// Rendered directly by the Rust GPU engine.
    Custom,
    /// Backed by a platform-native OS control / view handler.
    Native,
    /// Engine chooses `Custom` or `Native` per platform and context.
    #[default]
    Adaptive,
}

/// Flex main-axis direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FlexDirection {
    /// Horizontal left-to-right (or RTL mirrored) layout.
    Row,
    /// Vertical top-to-bottom layout.
    #[default]
    Column,
}

/// Box layout styling applied to a [`SceneNode`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct BoxStyle {
    /// Explicit logical pixel width, or `None` for auto sizing.
    pub width: Option<f32>,
    /// Explicit logical pixel height, or `None` for auto sizing.
    pub height: Option<f32>,
    /// Uniform inner padding in logical pixels.
    pub padding: f32,
    /// Space between child items in logical pixels.
    pub gap: f32,
    /// Flex container direction.
    pub direction: FlexDirection,
}

/// A single retained UI node in the engine scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneNode {
    /// Unique node identifier.
    pub id: NodeId,
    /// Component tag name (e.g. `"Column"`, `"Button"`, `"TextField"`).
    pub tag: String,
    /// Hybrid rendering mode (`ADR-0007`).
    pub mode: RenderMode,
    /// Text content (if any).
    pub text: String,
    /// Visibility flag (`false` hides the node from layout and paint).
    pub visible: bool,
    /// Layout style parameters.
    pub style: BoxStyle,
    /// Ordered child node IDs.
    pub children: Vec<NodeId>,
}

impl SceneNode {
    /// Creates a new visible node with default adaptive mode and empty text.
    #[must_use]
    pub fn new(id: NodeId, tag: impl Into<String>) -> Self {
        Self {
            id,
            tag: tag.into(),
            mode: RenderMode::Adaptive,
            text: String::new(),
            visible: true,
            style: BoxStyle::default(),
            children: Vec::new(),
        }
    }
}

/// Retained scene graph owned by the engine thread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneTree {
    /// Optional root node ID.
    pub root: Option<NodeId>,
    /// Retained nodes keyed by [`NodeId`].
    pub nodes: BTreeMap<NodeId, SceneNode>,
    /// Tracks whether layout/paint must be recomputed.
    pub dirty: bool,
}

impl Default for SceneTree {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneTree {
    /// Creates an empty scene tree.
    #[must_use]
    pub fn new() -> Self {
        Self { root: None, nodes: BTreeMap::new(), dirty: true }
    }

    /// Inserts or replaces a node and sets it as root if `root` is `None`.
    pub fn insert(&mut self, node: SceneNode) {
        let id = node.id;
        if self.root.is_none() {
            self.root = Some(id);
        }
        self.nodes.insert(id, node);
        self.dirty = true;
    }

    /// Updates node text and marks the scene dirty if found.
    pub fn set_text(&mut self, id: NodeId, text: impl Into<String>) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.text = text.into();
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Updates node visibility and marks the scene dirty if found.
    pub fn set_visible(&mut self, id: NodeId, visible: bool) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.visible = visible;
            self.dirty = true;
            true
        } else {
            false
        }
    }
}
