//! Translates a compiled [`CompiledScreen`] blueprint into an initial [`SceneTree`].

use adon_compiler::{AttrValue, CompiledNode, CompiledScreen, TemplatePart};
use adon_engine::{
    AlignItems, Background, BoxStyle, Color, FlexDirection, FlexWrap, JustifyContent, NodeId, PaintStyle, RenderMode,
    SceneNode, SceneTree, Shadow,
};
use std::collections::BTreeMap;

/// Converts a [`CompiledScreen`] from `adon-compiler` into a styled [`SceneTree`].
#[must_use]
pub fn build_scene_tree(screen: &CompiledScreen) -> SceneTree {
    let mut tree = SceneTree::new();
    let surface_bg =
        screen.tokens.get("$surface").and_then(|s| Color::from_hex(s)).unwrap_or_else(|| Color::rgb(248, 250, 252));
    let primary =
        screen.tokens.get("$primary").and_then(|s| Color::from_hex(s)).unwrap_or_else(|| Color::rgb(79, 70, 229));
    let default_radius = screen.tokens.get("$radius").and_then(|s| parse_f32(s)).unwrap_or(12.0);
    let dark_surface = is_dark_color(surface_bg);
    let default_text = if dark_surface { Color::rgb(248, 250, 252) } else { Color::rgb(15, 23, 42) };

    for node in &screen.nodes {
        let mut snode = SceneNode::new(NodeId(node.id), &node.tag);
        snode.widget_id = node.widget_id.clone();
        snode.mode = match node.mode.as_str() {
            "custom" => RenderMode::Custom,
            "native" => RenderMode::Native,
            _ => RenderMode::Adaptive,
        };
        snode.children = node.children.iter().copied().map(NodeId).collect();
        snode.interactive = !node.events.is_empty() || matches!(node.tag.as_str(), "Button" | "Switch" | "Checkbox");
        snode.text = static_initial_text(node);

        apply_default_component_style(
            node,
            &mut snode,
            surface_bg,
            primary,
            default_text,
            default_radius,
            dark_surface,
        );
        apply_css_declarations(&node.style, &mut snode);
        apply_initial_attrs(node, &mut snode);

        let id = snode.id;
        tree.insert(snode);
        if node.id == screen.root {
            tree.root = Some(id);
        }
    }

    tree
}

fn static_initial_text(node: &CompiledNode) -> String {
    let mut out = String::new();
    for part in &node.text_parts {
        if let TemplatePart::Text(t) = part {
            out.push_str(t);
        }
    }
    out
}

fn is_dark_color(c: Color) -> bool {
    let lum = 0.2126 * f32::from(c.r) + 0.7152 * f32::from(c.g) + 0.0722 * f32::from(c.b);
    lum < 128.0
}

fn apply_default_component_style(
    cnode: &CompiledNode,
    snode: &mut SceneNode,
    surface_bg: Color,
    primary: Color,
    default_text: Color,
    default_radius: f32,
    dark_surface: bool,
) {
    snode.paint = PaintStyle { text_color: default_text, font_size: 16.0, font_weight: 400.0, ..PaintStyle::default() };

    match cnode.tag.as_str() {
        "Screen" => {
            snode.style = BoxStyle {
                direction: FlexDirection::Column,
                padding: 0.0,
                gap: 12.0,
                flex_grow: 1.0,
                ..BoxStyle::default()
            };
            snode.paint.background = Some(Background::Solid(surface_bg));
        }
        "Column" => {
            snode.style = BoxStyle { direction: FlexDirection::Column, gap: 12.0, ..BoxStyle::default() };
        }
        "Row" => {
            snode.style = BoxStyle {
                direction: FlexDirection::Row,
                gap: 12.0,
                align_items: Some(AlignItems::Center),
                ..BoxStyle::default()
            };
        }
        "ScrollView" => {
            snode.style = BoxStyle {
                direction: FlexDirection::Column,
                gap: 12.0,
                flex_grow: 1.0,
                overflow_clip: true,
                ..BoxStyle::default()
            };
        }
        "Card" => {
            snode.style = BoxStyle { direction: FlexDirection::Column, padding: 16.0, gap: 8.0, ..BoxStyle::default() };
            let card_bg = if dark_surface { Color::rgb(24, 32, 48) } else { Color::rgb(255, 255, 255) };
            let border = if dark_surface { Color::rgba(71, 85, 105, 170) } else { Color::rgb(226, 232, 240) };
            snode.paint.background = Some(Background::Solid(card_bg));
            snode.paint.border_color = Some(border);
            snode.paint.border_width = 1.0;
            snode.paint.border_radius = default_radius.max(12.0);
            snode.paint.shadow =
                Some(Shadow { offset_x: 0.0, offset_y: 4.0, blur_radius: 10.0, color: Color::rgba(15, 23, 42, 26) });
        }
        "Button" => {
            snode.style = BoxStyle {
                min_width: Some(120.0),
                min_height: Some(48.0),
                padding: 14.0,
                align_items: Some(AlignItems::Center),
                justify_content: Some(JustifyContent::Center),
                ..BoxStyle::default()
            };
            let is_primary = cnode.kind.as_deref() == Some("primary");
            let bg = if is_primary {
                primary
            } else if dark_surface {
                Color::rgb(51, 65, 85)
            } else {
                Color::rgb(226, 232, 240)
            };
            let fg = if is_primary || dark_surface { Color::WHITE } else { Color::rgb(15, 23, 42) };
            snode.paint.background = Some(Background::Solid(bg));
            snode.paint.text_color = fg;
            snode.paint.font_size = 16.0;
            snode.paint.font_weight = 600.0;
            snode.paint.border_radius = default_radius;
            snode.paint.shadow =
                Some(Shadow { offset_x: 0.0, offset_y: 3.0, blur_radius: 8.0, color: Color::rgba(15, 23, 42, 45) });
        }
        "Text" => {
            snode.paint.font_size = 16.0;
        }
        _ => {}
    }
}

fn apply_css_declarations(decls: &BTreeMap<String, String>, snode: &mut SceneNode) {
    for (prop, val) in decls {
        match prop.as_str() {
            "width" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.width = Some(v);
                }
            }
            "height" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.height = Some(v);
                }
            }
            "min-width" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.min_width = Some(v);
                }
            }
            "min-height" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.min_height = Some(v);
                }
            }
            "max-width" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.max_width = Some(v);
                }
            }
            "padding" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.padding = v;
                }
            }
            "margin" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.margin = v;
                }
            }
            "gap" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.gap = v;
                }
            }
            "flex-grow" => {
                if let Some(v) = parse_f32(val) {
                    snode.style.flex_grow = v;
                }
            }
            "flex-direction" => match val.trim() {
                "row" => snode.style.direction = FlexDirection::Row,
                "column" => snode.style.direction = FlexDirection::Column,
                _ => {}
            },
            "flex-wrap" => match val.trim() {
                "wrap" => snode.style.wrap = FlexWrap::Wrap,
                "nowrap" => snode.style.wrap = FlexWrap::NoWrap,
                _ => {}
            },
            "align-items" => {
                snode.style.align_items = match val.trim() {
                    "start" | "flex-start" => Some(AlignItems::Start),
                    "center" => Some(AlignItems::Center),
                    "end" | "flex-end" => Some(AlignItems::End),
                    "stretch" => Some(AlignItems::Stretch),
                    _ => snode.style.align_items,
                };
            }
            "justify-content" => {
                snode.style.justify_content = match val.trim() {
                    "start" | "flex-start" => Some(JustifyContent::Start),
                    "center" => Some(JustifyContent::Center),
                    "end" | "flex-end" => Some(JustifyContent::End),
                    "space-between" => Some(JustifyContent::SpaceBetween),
                    _ => snode.style.justify_content,
                };
            }
            "background" | "background-color" => {
                if let Some(c) = Color::from_hex(val.trim()) {
                    snode.paint.background = Some(Background::Solid(c));
                }
            }
            "color" => {
                if let Some(c) = Color::from_hex(val.trim()) {
                    snode.paint.text_color = c;
                }
            }
            "font-size" => {
                if let Some(v) = parse_f32(val) {
                    snode.paint.font_size = v;
                }
            }
            "font-weight" => {
                if let Some(v) = parse_f32(val) {
                    snode.paint.font_weight = v;
                } else if val.trim() == "bold" {
                    snode.paint.font_weight = 700.0;
                }
            }
            "border-radius" => {
                if let Some(v) = parse_f32(val) {
                    snode.paint.border_radius = v;
                }
            }
            "border-color" => {
                if let Some(c) = Color::from_hex(val.trim()) {
                    snode.paint.border_color = Some(c);
                }
            }
            "border-width" => {
                if let Some(v) = parse_f32(val) {
                    snode.paint.border_width = v;
                }
            }
            "opacity" => {
                if let Some(v) = parse_f32(val) {
                    snode.opacity = v.clamp(0.0, 1.0);
                }
            }
            _ => {}
        }
    }
}

fn apply_initial_attrs(cnode: &CompiledNode, snode: &mut SceneNode) {
    if let Some(AttrValue::Literal(val)) = cnode.attrs.get("visible") {
        snode.visible = val != "false";
    }
    if let Some(AttrValue::Literal(val)) = cnode.attrs.get("disabled") {
        snode.enabled = val != "true";
    }
}

fn parse_f32(raw: &str) -> Option<f32> {
    let trimmed = raw.trim();
    let num = trimmed.strip_suffix("px").or_else(|| trimmed.strip_suffix("dp")).unwrap_or(trimmed).trim();
    num.parse::<f32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use adon_compiler::compile_project_screen;
    use std::path::Path;

    #[test]
    fn builds_styled_scene_tree_from_examples_counter() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter");
        let compiled = compile_project_screen(&dir, "index").expect("compile counter");
        let tree = build_scene_tree(&compiled);

        assert_eq!(tree.nodes.len(), 4);
        let btn_id = tree.node_by_widget_id("inc_btn").expect("inc_btn present");
        let btn = &tree.nodes[&btn_id];
        assert!(btn.interactive);
        assert!(btn.style.min_height.is_some_and(|h| h >= 48.0));
        assert_eq!(btn.paint.background, Some(Background::Solid(Color::rgb(79, 70, 229))));

        let label_id = tree.node_by_widget_id("count_label").expect("count_label present");
        let label = &tree.nodes[&label_id];
        assert_eq!(label.paint.font_size, 28.0);
    }
}
