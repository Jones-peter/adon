use adon_engine::{
    Background, BoxStyle, Color, FlexDirection, FlexWrap, LinearGradient, NodeId, PaintStyle, RenderMode, SceneNode,
    SceneTree, Shadow,
};

pub const ROOT_ID: NodeId = NodeId(1);
pub const HEADER_ID: NodeId = NodeId(2);
pub const TITLE_ID: NodeId = NodeId(3);
pub const SUBTITLE_ID: NodeId = NodeId(4);
pub const SCROLL_GRID_ID: NodeId = NodeId(5);
pub const FIRST_CARD_ID: u64 = 100;
pub const CARD_COUNT: u64 = 100;

/// Builds a 100-card, gradient-header, complex-script showcase `SceneTree`.
pub fn build_showcase_scene(width: f32, height: f32, gpu_summary: &str) -> SceneTree {
    let mut tree = SceneTree::new();

    let mut root = SceneNode::new(ROOT_ID, "Screen");
    root.style = BoxStyle {
        width: Some(width),
        height: Some(height),
        padding: 20.0,
        gap: 16.0,
        direction: FlexDirection::Column,
        ..BoxStyle::default()
    };
    root.paint.background = Some(Background::Solid(Color::rgb(11, 15, 25)));
    root.children = vec![HEADER_ID, SCROLL_GRID_ID];

    let mut header = SceneNode::new(HEADER_ID, "Card");
    header.style = BoxStyle { padding: 20.0, gap: 6.0, direction: FlexDirection::Column, ..BoxStyle::default() };
    header.paint = PaintStyle {
        background: Some(Background::LinearGradient(LinearGradient {
            start: Color::rgb(79, 70, 229),
            end: Color::rgb(14, 165, 233),
            angle_deg: 18.0,
        })),
        border_radius: 16.0,
        shadow: Some(Shadow { offset_x: 0.0, offset_y: 8.0, blur_radius: 14.0, color: Color::rgba(0, 0, 0, 140) }),
        ..PaintStyle::default()
    };
    header.children = vec![TITLE_ID, SUBTITLE_ID];

    let mut title = SceneNode::new(TITLE_ID, "Text");
    title.paint = PaintStyle { text_color: Color::WHITE, font_size: 24.0, font_weight: 700.0, ..PaintStyle::default() };
    title.text = "adon GPU Engine · வணக்கம் adon! · مرحبا 🚀".to_owned();

    let mut subtitle = SceneNode::new(SUBTITLE_ID, "Text");
    subtitle.paint = PaintStyle {
        text_color: Color::rgb(224, 242, 254),
        font_size: 14.0,
        font_weight: 500.0,
        ..PaintStyle::default()
    };
    subtitle.text = format!("{gpu_summary} · Pure-Rust wgpu + Vello + Parley · Scroll or click any card");

    let mut grid = SceneNode::new(SCROLL_GRID_ID, "ScrollView");
    grid.style = BoxStyle {
        flex_grow: 1.0,
        padding: 4.0,
        gap: 14.0,
        direction: FlexDirection::Row,
        wrap: FlexWrap::Wrap,
        overflow_clip: true,
        ..BoxStyle::default()
    };

    let accents = [
        Color::rgb(99, 102, 241),
        Color::rgb(14, 165, 233),
        Color::rgb(16, 185, 129),
        Color::rgb(245, 158, 11),
        Color::rgb(236, 72, 153),
    ];

    let mut card_ids = Vec::with_capacity(CARD_COUNT as usize);
    let mut next_child_id = 10_000u64;

    for i in 0..CARD_COUNT {
        let card_id = NodeId(FIRST_CARD_ID + i);
        card_ids.push(card_id);
        let accent = accents[(i as usize) % accents.len()];

        let badge_id = NodeId(next_child_id);
        next_child_id += 1;
        let label_id = NodeId(next_child_id);
        next_child_id += 1;
        let meta_id = NodeId(next_child_id);
        next_child_id += 1;

        let mut badge = SceneNode::new(badge_id, "Card");
        badge.style = BoxStyle { width: Some(46.0), height: Some(22.0), padding: 3.0, ..BoxStyle::default() };
        badge.paint = PaintStyle {
            background: Some(Background::Solid(accent)),
            border_radius: 999.0,
            text_color: Color::WHITE,
            font_size: 11.0,
            font_weight: 700.0,
            ..PaintStyle::default()
        };
        badge.text = format!("#{:03}", i + 1);

        let mut label = SceneNode::new(label_id, "Text");
        label.paint = PaintStyle {
            text_color: Color::rgb(248, 250, 252),
            font_size: 15.0,
            font_weight: 600.0,
            ..PaintStyle::default()
        };
        label.text = if i % 2 == 0 {
            format!("Card {} · தமிழ் UI", i + 1)
        } else {
            format!("Card {} · Hybrid", i + 1)
        };

        let mut meta = SceneNode::new(meta_id, "Text");
        meta.paint = PaintStyle { text_color: Color::rgb(148, 163, 184), font_size: 12.0, ..PaintStyle::default() };
        meta.text = "taffy + vello + parley".to_owned();

        let mut card = SceneNode::new(card_id, "Card");
        card.mode = RenderMode::Custom;
        card.interactive = true;
        card.style = BoxStyle {
            width: Some(224.0),
            height: Some(108.0),
            padding: 14.0,
            gap: 8.0,
            direction: FlexDirection::Column,
            ..BoxStyle::default()
        };
        card.paint = PaintStyle {
            background: Some(Background::Solid(Color::rgb(24, 32, 48))),
            border_color: Some(Color::rgba(71, 85, 105, 170)),
            border_width: 1.25,
            border_radius: 14.0,
            shadow: Some(Shadow { offset_x: 0.0, offset_y: 4.0, blur_radius: 8.0, color: Color::rgba(0, 0, 0, 110) }),
            ..PaintStyle::default()
        };
        card.children = vec![badge_id, label_id, meta_id];

        tree.insert(badge);
        tree.insert(label);
        tree.insert(meta);
        tree.insert(card);
    }

    grid.children = card_ids;
    tree.insert(root);
    tree.insert(header);
    tree.insert(title);
    tree.insert(subtitle);
    tree.insert(grid);
    tree.root = Some(ROOT_ID);
    tree
}
