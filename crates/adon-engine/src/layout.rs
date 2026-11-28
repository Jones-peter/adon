//! Incremental flexbox layout powered by `taffy` with `Parley` text measurement.

use crate::scene::{AlignItems, FlexDirection, FlexWrap, JustifyContent, NodeId, SceneTree};
use crate::text::TextEngine;
use std::collections::HashMap;
use taffy::prelude::*;
use thiserror::Error;

/// Computed layout rectangle in logical pixels relative to the viewport origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutRect {
    /// Horizontal offset from viewport left edge.
    pub x: f32,
    /// Vertical offset from viewport top edge.
    pub y: f32,
    /// Computed width.
    pub width: f32,
    /// Computed height.
    pub height: f32,
}

/// Errors produced during scene layout computation.
#[derive(Debug, Error)]
pub enum LayoutError {
    /// Scene refers to a node ID that does not exist.
    #[error("missing scene node `{0:?}`")]
    MissingNode(NodeId),
    /// Internal `taffy` error.
    #[error("layout engine error: {0}")]
    Taffy(#[from] taffy::TaffyError),
}

#[derive(Clone)]
struct MeasureNode {
    text: String,
    font_size: f32,
    font_weight: f32,
}

/// Computes absolute viewport-relative layout rectangles using an internal [`TextEngine`].
pub fn compute_layout(
    tree: &SceneTree,
    viewport_width: f32,
    viewport_height: f32,
) -> Result<HashMap<NodeId, LayoutRect>, LayoutError> {
    let mut text_engine = TextEngine::new();
    compute_layout_with_text(tree, &mut text_engine, viewport_width, viewport_height)
}

/// Computes absolute viewport-relative layout rectangles using a persistent [`TextEngine`].
pub fn compute_layout_with_text(
    tree: &SceneTree,
    text_engine: &mut TextEngine,
    viewport_width: f32,
    viewport_height: f32,
) -> Result<HashMap<NodeId, LayoutRect>, LayoutError> {
    let Some(root_id) = tree.root else {
        return Ok(HashMap::new());
    };

    let mut taffy: TaffyTree<MeasureNode> = TaffyTree::new();
    let mut map: HashMap<NodeId, taffy::NodeId> = HashMap::new();

    let root_taffy = build_taffy_node(tree, root_id, &mut taffy, &mut map)?;
    taffy.compute_layout_with_measure(
        root_taffy,
        Size { width: AvailableSpace::Definite(viewport_width), height: AvailableSpace::Definite(viewport_height) },
        |known_dimensions, available_space, _node_id, node_context, _style| {
            if let Size { width: Some(w), height: Some(h) } = known_dimensions {
                return Size { width: w, height: h };
            }
            let Some(ctx) = node_context else {
                return Size::ZERO;
            };
            if ctx.text.is_empty() {
                return Size::ZERO;
            }
            let constraint_width = known_dimensions.width.or(match available_space.width {
                AvailableSpace::Definite(w) => Some(w),
                _ => None,
            });
            let (tw, th) = text_engine.measure_text(&ctx.text, ctx.font_size, ctx.font_weight, constraint_width);
            Size { width: known_dimensions.width.unwrap_or(tw), height: known_dimensions.height.unwrap_or(th) }
        },
    )?;

    let mut out = HashMap::with_capacity(map.len());
    collect_rects(tree, root_id, 0.0, 0.0, &taffy, &map, &mut out)?;
    Ok(out)
}

/// Caching wrapper around [`compute_layout_with_text`] that skips `taffy` relayout
/// when only paint attributes (hover, pressed, opacity, color) or animation ticks change.
#[derive(Debug, Default)]
pub struct LayoutCache {
    last_layout_version: u64,
    last_width_bits: u32,
    last_height_bits: u32,
    has_cached: bool,
    rects: HashMap<NodeId, LayoutRect>,
    /// Number of frames served from cache without recomputing `taffy`.
    pub hits: u64,
    /// Number of full `taffy` layout recomputations performed.
    pub misses: u64,
}

impl LayoutCache {
    /// Creates an empty [`LayoutCache`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears cached rects so the next call recomputes layout.
    pub fn invalidate(&mut self) {
        self.has_cached = false;
    }

    /// Borrows the most recently computed layout rectangles.
    #[must_use]
    pub fn rects(&self) -> &HashMap<NodeId, LayoutRect> {
        &self.rects
    }

    /// Returns cached layout rects when `(tree.layout_version, width, height)` is unchanged.
    pub fn compute(
        &mut self,
        tree: &SceneTree,
        text_engine: &mut TextEngine,
        width: f32,
        height: f32,
    ) -> Result<&HashMap<NodeId, LayoutRect>, LayoutError> {
        let w_bits = width.to_bits();
        let h_bits = height.to_bits();
        if self.has_cached
            && self.last_layout_version == tree.layout_version
            && self.last_width_bits == w_bits
            && self.last_height_bits == h_bits
        {
            self.hits += 1;
            return Ok(&self.rects);
        }

        self.misses += 1;
        self.rects = compute_layout_with_text(tree, text_engine, width, height)?;
        self.last_layout_version = tree.layout_version;
        self.last_width_bits = w_bits;
        self.last_height_bits = h_bits;
        self.has_cached = true;
        Ok(&self.rects)
    }
}

fn build_taffy_node(
    tree: &SceneTree,
    id: NodeId,
    taffy: &mut TaffyTree<MeasureNode>,
    map: &mut HashMap<NodeId, taffy::NodeId>,
) -> Result<taffy::NodeId, LayoutError> {
    let node = tree.nodes.get(&id).ok_or(LayoutError::MissingNode(id))?;
    let mut child_ids = Vec::with_capacity(node.children.len());
    for &cid in &node.children {
        child_ids.push(build_taffy_node(tree, cid, taffy, map)?);
    }

    let style = Style {
        display: if node.visible { Display::Flex } else { Display::None },
        flex_direction: match node.style.direction {
            FlexDirection::Row => taffy::FlexDirection::Row,
            FlexDirection::Column => taffy::FlexDirection::Column,
        },
        flex_wrap: match node.style.wrap {
            FlexWrap::NoWrap => taffy::FlexWrap::NoWrap,
            FlexWrap::Wrap => taffy::FlexWrap::Wrap,
        },
        align_items: node.style.align_items.map(|a| match a {
            AlignItems::Start => taffy::AlignItems::FlexStart,
            AlignItems::Center => taffy::AlignItems::Center,
            AlignItems::End => taffy::AlignItems::FlexEnd,
            AlignItems::Stretch => taffy::AlignItems::Stretch,
        }),
        justify_content: node.style.justify_content.map(|j| match j {
            JustifyContent::Start => taffy::JustifyContent::FlexStart,
            JustifyContent::Center => taffy::JustifyContent::Center,
            JustifyContent::End => taffy::JustifyContent::FlexEnd,
            JustifyContent::SpaceBetween => taffy::JustifyContent::SpaceBetween,
        }),
        flex_grow: node.style.flex_grow,
        size: Size {
            width: node.style.width.map_or(Dimension::Auto, Dimension::Length),
            height: node.style.height.map_or(Dimension::Auto, Dimension::Length),
        },
        min_size: Size {
            width: node.style.min_width.map_or(Dimension::Auto, Dimension::Length),
            height: node.style.min_height.map_or(Dimension::Auto, Dimension::Length),
        },
        max_size: Size {
            width: node.style.max_width.map_or(Dimension::Auto, Dimension::Length),
            height: Dimension::Auto,
        },
        margin: Rect::length(node.style.margin),
        padding: Rect::length(node.style.padding),
        gap: Size::length(node.style.gap),
        ..Style::default()
    };

    let tid = if child_ids.is_empty() {
        taffy.new_leaf_with_context(
            style,
            MeasureNode {
                text: node.text.clone(),
                font_size: node.paint.font_size,
                font_weight: node.paint.font_weight,
            },
        )?
    } else {
        taffy.new_with_children(style, &child_ids)?
    };
    map.insert(id, tid);
    Ok(tid)
}

fn collect_rects(
    tree: &SceneTree,
    id: NodeId,
    parent_x: f32,
    parent_y: f32,
    taffy: &TaffyTree<MeasureNode>,
    map: &HashMap<NodeId, taffy::NodeId>,
    out: &mut HashMap<NodeId, LayoutRect>,
) -> Result<(), LayoutError> {
    let node = tree.nodes.get(&id).ok_or(LayoutError::MissingNode(id))?;
    if !node.visible {
        return Ok(());
    }
    let tid = map[&id];
    let layout = taffy.layout(tid)?;
    let abs_x = parent_x + layout.location.x;
    let abs_y = parent_y + layout.location.y;

    out.insert(id, LayoutRect { x: abs_x, y: abs_y, width: layout.size.width, height: layout.size.height });

    let child_origin_y = abs_y - node.scroll_offset_y;
    for &cid in &node.children {
        collect_rects(tree, cid, abs_x, child_origin_y, taffy, map, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{BoxStyle, SceneNode};

    #[test]
    fn empty_scene_returns_empty_layout() {
        let tree = SceneTree::new();
        let rects = compute_layout(&tree, 400.0, 800.0).unwrap();
        assert!(rects.is_empty());
    }

    #[test]
    fn column_stacks_children_with_padding_and_gap() {
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Column");
        root.style = BoxStyle {
            width: Some(300.0),
            height: Some(500.0),
            padding: 16.0,
            gap: 10.0,
            direction: FlexDirection::Column,
            ..BoxStyle::default()
        };
        root.children = vec![NodeId(2), NodeId(3)];

        let mut c1 = SceneNode::new(NodeId(2), "Button");
        c1.style.height = Some(48.0);
        let mut c2 = SceneNode::new(NodeId(3), "Button");
        c2.style.height = Some(48.0);

        tree.insert(root);
        tree.insert(c1);
        tree.insert(c2);

        let rects = compute_layout(&tree, 300.0, 500.0).unwrap();
        assert_eq!(rects[&NodeId(2)].x, 16.0);
        assert_eq!(rects[&NodeId(2)].y, 16.0);
        assert_eq!(rects[&NodeId(2)].height, 48.0);
        assert_eq!(rects[&NodeId(3)].y, 16.0 + 48.0 + 10.0);
    }

    #[test]
    fn hidden_child_is_excluded_from_rects() {
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Row");
        root.style.direction = FlexDirection::Row;
        root.children = vec![NodeId(2), NodeId(3)];

        let mut c1 = SceneNode::new(NodeId(2), "Text");
        c1.visible = false;
        c1.style.width = Some(100.0);
        let mut c2 = SceneNode::new(NodeId(3), "Text");
        c2.style.width = Some(80.0);
        c2.style.height = Some(24.0);

        tree.insert(root);
        tree.insert(c1);
        tree.insert(c2);

        let rects = compute_layout(&tree, 400.0, 200.0).unwrap();
        assert!(!rects.contains_key(&NodeId(2)));
        assert_eq!(rects[&NodeId(3)].x, 0.0);
    }

    #[test]
    fn flex_wrap_scroll_offset_and_intrinsic_text_sizing() {
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Row");
        root.style = BoxStyle {
            width: Some(220.0),
            height: Some(300.0),
            gap: 10.0,
            direction: FlexDirection::Row,
            wrap: FlexWrap::Wrap,
            ..BoxStyle::default()
        };
        root.scroll_offset_y = 25.0;
        root.children = vec![NodeId(2), NodeId(3), NodeId(4)];
        tree.insert(root);

        for id in [2, 3] {
            let mut card = SceneNode::new(NodeId(id), "Card");
            card.style.width = Some(100.0);
            card.style.height = Some(50.0);
            tree.insert(card);
        }
        let mut txt = SceneNode::new(NodeId(4), "Text");
        txt.text = "வணக்கம் adon wrapped!".to_owned();
        tree.insert(txt);

        let rects = compute_layout(&tree, 220.0, 300.0).unwrap();
        assert_eq!(rects[&NodeId(2)].y, -25.0);
        // 3rd child wraps onto second row
        assert!(rects[&NodeId(4)].y > rects[&NodeId(2)].y + 40.0);
        assert!(rects[&NodeId(4)].width > 10.0);
        assert!(rects[&NodeId(4)].height > 10.0);
    }

    #[test]
    fn layout_cache_skips_relayout_for_paint_only_mutations() {
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Column");
        root.style.width = Some(300.0);
        root.children = vec![NodeId(2)];
        let mut child = SceneNode::new(NodeId(2), "Text");
        child.text = "Hello".to_owned();
        tree.insert(root);
        tree.insert(child);

        let mut text = TextEngine::new();
        let mut cache = LayoutCache::new();

        let _ = cache.compute(&tree, &mut text, 300.0, 400.0).unwrap();
        assert_eq!((cache.hits, cache.misses), (0, 1));

        // Paint-only updates (hover/opacity) must hit the cache.
        tree.set_hovered(NodeId(2), true);
        tree.set_opacity(NodeId(2), 0.75);
        let _ = cache.compute(&tree, &mut text, 300.0, 400.0).unwrap();
        assert_eq!((cache.hits, cache.misses), (1, 1));

        // Text change must invalidate layout and trigger a cache miss.
        tree.set_text(NodeId(2), "Hello adon!");
        let _ = cache.compute(&tree, &mut text, 300.0, 400.0).unwrap();
        assert_eq!((cache.hits, cache.misses), (1, 2));
    }
}
