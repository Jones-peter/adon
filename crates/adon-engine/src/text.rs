//! Complex-script text shaping and caching built on `Parley` + `HarfRust`.

use crate::scene::Color;
use parley::{FontContext, FontWeight, Layout, LayoutContext, StyleProperty};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TextCacheKey {
    text: String,
    font_size_bits: u32,
    font_weight_bits: u32,
    max_width_bits: Option<u32>,
    color: [u8; 4],
}

impl TextCacheKey {
    fn new(text: &str, font_size: f32, font_weight: f32, max_width: Option<f32>, color: Color) -> Self {
        Self {
            text: text.to_owned(),
            font_size_bits: (font_size * 4.0).round().to_bits(),
            font_weight_bits: font_weight.round().to_bits(),
            max_width_bits: max_width.map(|w| (w * 2.0).round().to_bits()),
            color: color.to_rgba_array(),
        }
    }
}

/// Persistent text shaping engine with system font discovery and layout cache.
pub struct TextEngine {
    font_cx: FontContext,
    layout_cx: LayoutContext<[u8; 4]>,
    cache: HashMap<TextCacheKey, Layout<[u8; 4]>>,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEngine {
    /// Creates a new `TextEngine` backed by system fonts and fallback chains.
    #[must_use]
    pub fn new() -> Self {
        Self { font_cx: FontContext::new(), layout_cx: LayoutContext::new(), cache: HashMap::new() }
    }

    /// Shapes, line-breaks, and caches a text paragraph for `(text, size, weight, max_width, color)`.
    pub fn shape_and_cache(
        &mut self,
        text: &str,
        font_size: f32,
        font_weight: f32,
        max_width: Option<f32>,
        color: Color,
    ) -> &Layout<[u8; 4]> {
        let key = TextCacheKey::new(text, font_size, font_weight, max_width, color);
        self.cache.entry(key).or_insert_with(|| {
            let mut builder = self.layout_cx.ranged_builder(&mut self.font_cx, text, 1.0, true);
            builder.push_default(StyleProperty::FontSize(font_size));
            builder.push_default(StyleProperty::FontWeight(FontWeight::new(font_weight)));
            builder.push_default(StyleProperty::Brush(color.to_rgba_array()));
            let mut layout = builder.build(text);
            layout.break_all_lines(max_width);
            layout
        })
    }

    /// Measures `(width, height)` in logical pixels for layout integration.
    pub fn measure_text(&mut self, text: &str, font_size: f32, font_weight: f32, max_width: Option<f32>) -> (f32, f32) {
        if text.is_empty() {
            return (0.0, 0.0);
        }
        let layout = self.shape_and_cache(text, font_size, font_weight, max_width, Color::BLACK);
        (layout.width().ceil(), layout.height().ceil())
    }

    /// Number of cached shaped layouts currently retained.
    #[must_use]
    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    /// Clears the shaped layout cache.
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_latin_tamil_arabic_and_wraps_text() {
        let mut engine = TextEngine::new();
        let (lw, lh) = engine.measure_text("Hello adon", 18.0, 400.0, None);
        let (tw, th) = engine.measure_text("வணக்கம் adon!", 18.0, 400.0, None);
        let (aw, ah) = engine.measure_text("مرحبا adon", 18.0, 400.0, None);

        assert!(lw > 20.0 && lh > 10.0);
        assert!(tw > 20.0 && th > 10.0);
        assert!(aw > 20.0 && ah > 10.0);

        let long_text = "adon separates layout, style, and Python state cleanly across mobile and desktop.";
        let (_, single_h) = engine.measure_text(long_text, 16.0, 400.0, None);
        let (wrapped_w, wrapped_h) = engine.measure_text(long_text, 16.0, 400.0, Some(140.0));
        assert!(wrapped_w <= 145.0);
        assert!(wrapped_h > single_h);

        let before = engine.cache_len();
        let _ = engine.measure_text("Hello adon", 18.0, 400.0, None);
        assert_eq!(engine.cache_len(), before);
    }
}
