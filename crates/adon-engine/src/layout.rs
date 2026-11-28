//! Incremental flexbox layout powered by `taffy`.

use crate::scene::{FlexDirection, NodeId, SceneTree};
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

/// Computes absolute viewport-relative layout rectangles for every visible node.
pub fn compute_layout(
    tree: &SceneTree,
    viewport_width: f32,
    viewport_height: f32,
) -> Result<HashMap<NodeId, LayoutRect>, LayoutError> {
    let Some(root_id) = tree.root else {
        return Ok(HashMap::new());
    };

    let mut taffy: TaffyTree<()> = TaffyTree::new();
    let mut map: HashMap<NodeId, taffy::NodeId> = HashMap::new();

    let root_taffy = build_taffy_node(tree, root_id, &mut taffy, &mut map)?;
    taffy.compute_layout(
        root_taffy,
        Size { width: AvailableSpace::Definite(viewport_width), height: AvailableSpace::Definite(viewport_height) },
    )?;

    let mut out = HashMap::with_capacity(map.len());
    collect_rects(tree, root_id, 0.0, 0.0, &taffy, &map, &mut out)?;
    Ok(out)
}

fn build_taffy_node(
    tree: &SceneTree,
    id: NodeId,
    taffy: &mut TaffyTree<()>,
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
        size: Size {
            width: node.style.width.map_or(Dimension::Auto, Dimension::Length),
            height: node.style.height.map_or(Dimension::Auto, Dimension::Length),
        },
        padding: Rect::length(node.style.padding),
        gap: Size::length(node.style.gap),
        ..Style::default()
    };

    let tid = if child_ids.is_empty() { taffy.new_leaf(style)? } else { taffy.new_with_children(style, &child_ids)? };
    map.insert(id, tid);
    Ok(tid)
}

fn collect_rects(
    tree: &SceneTree,
    id: NodeId,
    parent_x: f32,
    parent_y: f32,
    taffy: &TaffyTree<()>,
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

    for &cid in &node.children {
        collect_rects(tree, cid, abs_x, abs_y, taffy, map, out)?;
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
}
