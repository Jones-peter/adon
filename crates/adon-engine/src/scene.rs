//! Retained scene tree, visual styling primitives, hit testing, and hybrid
//! component rendering modes (`ADR-0007`).

use crate::layout::LayoutRect;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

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

/// 8-bit sRGBA color value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0..=255`).
    pub a: u8,
}

impl Color {
    /// Transparent black (`#00000000`).
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    /// Opaque white (`#FFFFFF`).
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Opaque black (`#000000`).
    pub const BLACK: Self = Self::rgb(0, 0, 0);

    /// Constructs an opaque RGB color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Constructs an RGBA color.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#RGB`, `#RRGGBB`, or `#RRGGBBAA` hex strings.
    #[must_use]
    pub fn from_hex(hex: &str) -> Option<Self> {
        let raw = hex.strip_prefix('#').unwrap_or(hex);
        match raw.len() {
            3 => {
                let r = u8::from_str_radix(&raw[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&raw[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&raw[2..3], 16).ok()? * 17;
                Some(Self::rgb(r, g, b))
            }
            6 => {
                let r = u8::from_str_radix(&raw[0..2], 16).ok()?;
                let g = u8::from_str_radix(&raw[2..4], 16).ok()?;
                let b = u8::from_str_radix(&raw[4..6], 16).ok()?;
                Some(Self::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&raw[0..2], 16).ok()?;
                let g = u8::from_str_radix(&raw[2..4], 16).ok()?;
                let b = u8::from_str_radix(&raw[4..6], 16).ok()?;
                let a = u8::from_str_radix(&raw[6..8], 16).ok()?;
                Some(Self::rgba(r, g, b, a))
            }
            _ => None,
        }
    }

    /// Returns `[r, g, b, a]` byte array.
    #[must_use]
    pub const fn to_rgba_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Two-stop linear gradient background.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LinearGradient {
    /// Start color stop.
    pub start: Color,
    /// End color stop.
    pub end: Color,
    /// Angle in degrees (`0` = left-to-right, `90` = top-to-bottom).
    pub angle_deg: f32,
}

/// Node background fill style.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Background {
    /// Solid color fill.
    Solid(Color),
    /// Linear two-stop gradient fill.
    LinearGradient(LinearGradient),
}

/// Outer drop shadow for rounded rectangles.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    /// Horizontal offset in logical pixels.
    pub offset_x: f32,
    /// Vertical offset in logical pixels.
    pub offset_y: f32,
    /// Gaussian blur standard deviation in logical pixels.
    pub blur_radius: f32,
    /// Shadow color including alpha.
    pub color: Color,
}

/// Visual paint styling applied when rendering a [`SceneNode`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PaintStyle {
    /// Optional fill background.
    pub background: Option<Background>,
    /// Optional border stroke color.
    pub border_color: Option<Color>,
    /// Border stroke width in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub border_radius: f32,
    /// Optional drop shadow.
    pub shadow: Option<Shadow>,
    /// Node opacity (`0.0..=1.0`).
    pub opacity: f32,
    /// Text foreground color.
    pub text_color: Color,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Font weight (`100.0..=900.0`, default `400.0`).
    pub font_weight: f32,
}

impl Default for PaintStyle {
    fn default() -> Self {
        Self {
            background: None,
            border_color: None,
            border_width: 0.0,
            border_radius: 0.0,
            shadow: None,
            opacity: 1.0,
            text_color: Color::rgb(17, 24, 39),
            font_size: 16.0,
            font_weight: 400.0,
        }
    }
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

/// Flex wrapping behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FlexWrap {
    /// Single line container.
    #[default]
    NoWrap,
    /// Wrap children onto multiple lines/columns.
    Wrap,
}

/// Cross-axis alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignItems {
    /// Pack to start of cross axis.
    Start,
    /// Center along cross axis.
    Center,
    /// Pack to end of cross axis.
    End,
    /// Stretch to fill cross axis.
    Stretch,
}

/// Main-axis justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JustifyContent {
    /// Pack to start.
    Start,
    /// Center along main axis.
    Center,
    /// Pack to end.
    End,
    /// Equal space between items.
    SpaceBetween,
}

/// Box layout styling applied to a [`SceneNode`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct BoxStyle {
    /// Explicit logical pixel width, or `None` for auto sizing.
    pub width: Option<f32>,
    /// Explicit logical pixel height, or `None` for auto sizing.
    pub height: Option<f32>,
    /// Optional minimum width.
    pub min_width: Option<f32>,
    /// Optional minimum height.
    pub min_height: Option<f32>,
    /// Optional maximum width.
    pub max_width: Option<f32>,
    /// Uniform outer margin in logical pixels.
    pub margin: f32,
    /// Uniform inner padding in logical pixels.
    pub padding: f32,
    /// Space between child items in logical pixels.
    pub gap: f32,
    /// Flex container direction.
    pub direction: FlexDirection,
    /// Flex wrap behavior.
    pub wrap: FlexWrap,
    /// Cross-axis child alignment.
    pub align_items: Option<AlignItems>,
    /// Main-axis child distribution.
    pub justify_content: Option<JustifyContent>,
    /// Flex grow factor (`0.0` disables grow).
    pub flex_grow: f32,
    /// Clips child rendering and hit testing to this node's bounds.
    pub overflow_clip: bool,
}

/// A single retained UI node in the engine scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneNode {
    /// Unique node identifier.
    pub id: NodeId,
    /// Optional widget ID from `.adon` markup (`id='...'`).
    pub widget_id: Option<String>,
    /// Component tag name (e.g. `"Column"`, `"Button"`, `"TextField"`).
    pub tag: String,
    /// Hybrid rendering mode (`ADR-0007`).
    pub mode: RenderMode,
    /// Text content (if any).
    pub text: String,
    /// Visibility flag (`false` hides the node from layout and paint).
    pub visible: bool,
    /// Whether an interactive control responds to user input.
    pub enabled: bool,
    /// Node opacity (`0.0..=1.0`).
    pub opacity: f32,
    /// Layout style parameters.
    pub style: BoxStyle,
    /// Visual paint styling.
    pub paint: PaintStyle,
    /// Ordered child node IDs.
    pub children: Vec<NodeId>,
    /// Whether this node participates in pointer hit testing.
    pub interactive: bool,
    /// Current hover state.
    pub hovered: bool,
    /// Current pointer pressed state.
    pub pressed: bool,
    /// Vertical scroll offset applied to children (in logical pixels).
    pub scroll_offset_y: f32,
}

impl SceneNode {
    /// Creates a new visible node with default adaptive mode and empty text.
    #[must_use]
    pub fn new(id: NodeId, tag: impl Into<String>) -> Self {
        Self {
            id,
            widget_id: None,
            tag: tag.into(),
            mode: RenderMode::Adaptive,
            text: String::new(),
            visible: true,
            enabled: true,
            opacity: 1.0,
            style: BoxStyle::default(),
            paint: PaintStyle::default(),
            children: Vec::new(),
            interactive: false,
            hovered: false,
            pressed: false,
            scroll_offset_y: 0.0,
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
    /// Tracks whether paint must be recomputed.
    pub dirty: bool,
    /// Tracks whether layout must be recomputed.
    pub layout_dirty: bool,
    /// Monotonically incremented whenever paint or layout mutates.
    pub version: u64,
    /// Monotonically incremented only when layout-affecting state mutates.
    pub layout_version: u64,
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
        Self { root: None, nodes: BTreeMap::new(), dirty: true, layout_dirty: true, version: 0, layout_version: 0 }
    }

    fn bump_paint(&mut self) {
        self.dirty = true;
        self.version = self.version.wrapping_add(1);
    }

    fn bump_layout(&mut self) {
        self.dirty = true;
        self.layout_dirty = true;
        self.version = self.version.wrapping_add(1);
        self.layout_version = self.layout_version.wrapping_add(1);
    }

    /// Inserts or replaces a node and sets it as root if `root` is `None`.
    pub fn insert(&mut self, node: SceneNode) {
        let id = node.id;
        if self.root.is_none() {
            self.root = Some(id);
        }
        self.nodes.insert(id, node);
        self.bump_layout();
    }

    /// Finds the [`NodeId`] matching a declarative markup `widget_id`, if present.
    #[must_use]
    pub fn node_by_widget_id(&self, widget_id: &str) -> Option<NodeId> {
        self.nodes.values().find(|n| n.widget_id.as_deref() == Some(widget_id)).map(|n| n.id)
    }

    /// Updates node text and marks layout/paint dirty if changed.
    pub fn set_text(&mut self, id: NodeId, text: impl Into<String>) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            let next = text.into();
            if node.text != next {
                node.text = next;
                self.bump_layout();
            }
            true
        } else {
            false
        }
    }

    /// Updates node visibility and marks layout/paint dirty if changed.
    pub fn set_visible(&mut self, id: NodeId, visible: bool) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            if node.visible != visible {
                node.visible = visible;
                self.bump_layout();
            }
            true
        } else {
            false
        }
    }

    /// Updates node enabled state (paint-only dirty if changed).
    pub fn set_enabled(&mut self, id: NodeId, enabled: bool) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            if node.enabled != enabled {
                node.enabled = enabled;
                if !enabled {
                    node.hovered = false;
                    node.pressed = false;
                }
                self.bump_paint();
            }
            true
        } else {
            false
        }
    }

    /// Updates node opacity (paint-only dirty if changed).
    pub fn set_opacity(&mut self, id: NodeId, opacity: f32) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            let clamped = opacity.clamp(0.0, 1.0);
            if (node.opacity - clamped).abs() > f32::EPSILON {
                node.opacity = clamped;
                self.bump_paint();
            }
            true
        } else {
            false
        }
    }

    /// Updates node background fill (paint-only dirty if changed).
    pub fn set_background(&mut self, id: NodeId, background: Option<Background>) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            if node.paint.background != background {
                node.paint.background = background;
                self.bump_paint();
            }
            true
        } else {
            false
        }
    }

    /// Updates hover state for a node (paint-only; skips `taffy` relayout).
    pub fn set_hovered(&mut self, id: NodeId, hovered: bool) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            if node.hovered != hovered {
                node.hovered = hovered;
                self.bump_paint();
            }
            true
        } else {
            false
        }
    }

    /// Updates pressed state for a node (paint-only; skips `taffy` relayout).
    pub fn set_pressed(&mut self, id: NodeId, pressed: bool) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            if node.pressed != pressed {
                node.pressed = pressed;
                self.bump_paint();
            }
            true
        } else {
            false
        }
    }

    /// Updates vertical scroll offset for a scrollable container node.
    pub fn set_scroll_y(&mut self, id: NodeId, offset_y: f32) -> bool {
        if let Some(node) = self.nodes.get_mut(&id) {
            let clamped = offset_y.max(0.0);
            if (node.scroll_offset_y - clamped).abs() > f32::EPSILON {
                node.scroll_offset_y = clamped;
                self.bump_layout();
            }
            true
        } else {
            false
        }
    }

    /// Returns the topmost interactive node at logical coordinates `(x, y)`.
    #[must_use]
    pub fn hit_test(&self, rects: &HashMap<NodeId, LayoutRect>, x: f32, y: f32) -> Option<NodeId> {
        fn walk(tree: &SceneTree, rects: &HashMap<NodeId, LayoutRect>, id: NodeId, x: f32, y: f32) -> Option<NodeId> {
            let node = tree.nodes.get(&id)?;
            if !node.visible {
                return None;
            }
            let rect = rects.get(&id)?;
            let inside = x >= rect.x && x <= rect.x + rect.width && y >= rect.y && y <= rect.y + rect.height;

            if node.style.overflow_clip && !inside {
                return None;
            }

            // Search children in reverse paint order so later siblings win.
            for &child in node.children.iter().rev() {
                if let Some(hit) = walk(tree, rects, child, x, y) {
                    return Some(hit);
                }
            }

            if node.interactive && inside {
                Some(id)
            } else {
                None
            }
        }

        let root = self.root?;
        walk(self, rects, root, x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_colors_and_tracks_version() {
        assert_eq!(Color::from_hex("#4f46e5"), Some(Color::rgb(79, 70, 229)));
        assert_eq!(Color::from_hex("#fff"), Some(Color::WHITE));
        assert_eq!(Color::from_hex("#11223380"), Some(Color::rgba(0x11, 0x22, 0x33, 0x80)));
        assert_eq!(Color::from_hex("xyz"), None);
        assert_eq!(Color::from_hex("#12"), None);

        let mut tree = SceneTree::new();
        assert_eq!(tree.version, 0);
        tree.insert(SceneNode::new(NodeId(1), "Screen"));
        assert_eq!(tree.version, 1);
        assert!(tree.set_text(NodeId(1), "Hi"));
        assert_eq!(tree.version, 2);
    }

    #[test]
    fn hit_test_respects_visibility_clip_and_reverse_paint_order() {
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Column");
        root.style.overflow_clip = true;
        root.children = vec![NodeId(2), NodeId(3)];

        let mut back = SceneNode::new(NodeId(2), "Card");
        back.interactive = true;
        let mut front = SceneNode::new(NodeId(3), "Card");
        front.interactive = true;

        tree.insert(root);
        tree.insert(back);
        tree.insert(front);

        let mut rects = HashMap::new();
        rects.insert(NodeId(1), LayoutRect { x: 0.0, y: 0.0, width: 200.0, height: 200.0 });
        rects.insert(NodeId(2), LayoutRect { x: 10.0, y: 10.0, width: 100.0, height: 100.0 });
        rects.insert(NodeId(3), LayoutRect { x: 50.0, y: 50.0, width: 100.0, height: 100.0 });

        assert_eq!(tree.hit_test(&rects, 75.0, 75.0), Some(NodeId(3)));
        assert_eq!(tree.hit_test(&rects, 20.0, 20.0), Some(NodeId(2)));
        assert_eq!(tree.hit_test(&rects, 250.0, 20.0), None);
    }
}
