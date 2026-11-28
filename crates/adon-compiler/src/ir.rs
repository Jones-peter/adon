//! Compiled UI blueprint and style resolution IR (`adon-compiler` -> `adon-runtime`/`adon-engine`).
//!
//! Resolves `:root` `$tokens`, CSS rules (`tag`, `.class`, `#id`, `:hover`, `:pressed`),
//! text `{expr}` template parts, event handler names (`on_tap`, etc.), and widget ID tables
//! cleanly without executing Python.

use crate::diagnostic::{Diagnostic, Position};
use crate::markup::{check_markup, parse_template_parts, AttrValue, Document, Node, TemplatePart};
use crate::style::{check_style, Stylesheet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// A compiled UI node inside a [`CompiledScreen`] blueprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledNode {
    /// Deterministic pre-order engine node identifier (1-based).
    pub id: u64,
    /// Component tag name (e.g., `"Screen"`, `"Column"`, `"Text"`, `"Button"`).
    pub tag: String,
    /// Optional explicit widget identifier from `id='...'`.
    pub widget_id: Option<String>,
    /// Resolved CSS class names from `class='...'`.
    pub classes: Vec<String>,
    /// Semantic variant (e.g., `"primary"`, `"secondary"`, `"danger"`).
    pub kind: Option<String>,
    /// Hybrid rendering mode (`"custom"`, `"native"`, or `"adaptive"`).
    pub mode: String,
    /// Parsed text/binding parts from inner text content.
    pub text_parts: Vec<TemplatePart>,
    /// Non-event attributes (such as `loading`, `disabled`, `visible`).
    pub attrs: BTreeMap<String, AttrValue>,
    /// Declarative event handlers (`"on_tap" => "increment"`).
    pub events: BTreeMap<String, String>,
    /// Ordered child node IDs.
    pub children: Vec<u64>,
    /// Resolved base style properties (with `$token` references expanded).
    pub style: BTreeMap<String, String>,
    /// Resolved `:hover` pseudo-state style overrides.
    pub hover_style: BTreeMap<String, String>,
    /// Resolved `:pressed` pseudo-state style overrides.
    pub pressed_style: BTreeMap<String, String>,
}

/// Serialized UI blueprint produced by compiling a `.adon` screen with `.adon.css` stylesheets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledScreen {
    /// Screen title from `<Screen title='...'>`.
    pub title: String,
    /// Root [`CompiledNode::id`].
    pub root: u64,
    /// Compiled nodes in deterministic pre-order.
    pub nodes: Vec<CompiledNode>,
    /// Mapping from `id='...'` widget name to numeric node ID.
    pub widget_ids: BTreeMap<String, u64>,
    /// Merged `:root` design tokens (resolved up to 8 levels deep).
    pub tokens: BTreeMap<String, String>,
}

/// Compiles a checked [`Document`] and ordered list of [`Stylesheet`]s into a [`CompiledScreen`].
#[must_use]
pub fn compile_screen(doc: &Document, sheets: &[Stylesheet]) -> CompiledScreen {
    let mut raw_tokens = BTreeMap::new();
    for sheet in sheets {
        for (k, v) in &sheet.tokens {
            raw_tokens.insert(k.clone(), v.clone());
        }
    }
    let tokens: BTreeMap<String, String> =
        raw_tokens.iter().map(|(k, v)| (k.clone(), resolve_tokens(v, &raw_tokens))).collect();

    let mut nodes = Vec::new();
    let mut widget_ids = BTreeMap::new();
    let mut next_id = 1u64;

    let title = doc
        .roots
        .first()
        .and_then(|r| match r.attrs.get("title") {
            Some(AttrValue::Literal(t)) => Some(t.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "adon App".to_owned());

    let root = if let Some(first) = doc.roots.first() {
        compile_node(first, sheets, &tokens, &mut next_id, &mut widget_ids, &mut nodes)
    } else {
        0
    };

    CompiledScreen { title, root, nodes, widget_ids, tokens }
}

/// Loads, checks, and compiles `screens/<screen_name>.adon` and all project `.adon.css` files.
pub fn compile_project_screen(project_dir: &Path, screen_name: &str) -> Result<CompiledScreen, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let mut sheets = Vec::new();

    let styles_dir = project_dir.join("styles");
    if styles_dir.is_dir() {
        let mut style_paths: Vec<_> = fs::read_dir(&styles_dir)
            .map_err(|e| vec![Diagnostic::new("styles", Position::new(1, 1), format!("cannot read styles dir: {e}"))])?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(".adon.css")))
            .collect();
        style_paths.sort();

        for path in style_paths {
            let display = path.to_string_lossy().replace('\\', "/");
            match fs::read_to_string(&path) {
                Ok(src) => match check_style(&display, &src) {
                    Ok(sheet) => sheets.push(sheet),
                    Err(mut diags) => errors.append(&mut diags),
                },
                Err(err) => {
                    errors.push(Diagnostic::new(display, Position::new(1, 1), format!("failed to read: {err}")))
                }
            }
        }
    }

    let screen_css = project_dir.join("screens").join(format!("{screen_name}.adon.css"));
    if screen_css.is_file() {
        let display = screen_css.to_string_lossy().replace('\\', "/");
        match fs::read_to_string(&screen_css) {
            Ok(src) => match check_style(&display, &src) {
                Ok(sheet) => sheets.push(sheet),
                Err(mut diags) => errors.append(&mut diags),
            },
            Err(err) => errors.push(Diagnostic::new(display, Position::new(1, 1), format!("failed to read: {err}"))),
        }
    }

    let markup_path = project_dir.join("screens").join(format!("{screen_name}.adon"));
    let display_markup = markup_path.to_string_lossy().replace('\\', "/");
    let markup_src = fs::read_to_string(&markup_path).map_err(|err| {
        vec![Diagnostic::new(
            &display_markup,
            Position::new(1, 1),
            format!("cannot read screen `{screen_name}`: {err}"),
        )]
    })?;

    let doc = match check_markup(&display_markup, &markup_src) {
        Ok(d) => d,
        Err(mut diags) => {
            errors.append(&mut diags);
            return Err(errors);
        }
    };

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(compile_screen(&doc, &sheets))
}

fn compile_node(
    node: &Node,
    sheets: &[Stylesheet],
    tokens: &BTreeMap<String, String>,
    next_id: &mut u64,
    widget_ids: &mut BTreeMap<String, u64>,
    out: &mut Vec<CompiledNode>,
) -> u64 {
    let id = *next_id;
    *next_id += 1;

    let widget_id = match node.attrs.get("id") {
        Some(AttrValue::Literal(s)) if !s.is_empty() => {
            widget_ids.insert(s.clone(), id);
            Some(s.clone())
        }
        _ => None,
    };

    let classes: Vec<String> = match node.attrs.get("class") {
        Some(AttrValue::Literal(c)) => c.split_whitespace().map(str::to_owned).collect(),
        _ => Vec::new(),
    };

    let kind = match node.attrs.get("kind") {
        Some(AttrValue::Literal(k)) if !k.is_empty() => Some(k.clone()),
        _ => None,
    };

    let mode = match node.attrs.get("mode") {
        Some(AttrValue::Literal(m)) if matches!(m.as_str(), "custom" | "native" | "adaptive") => m.clone(),
        _ => "adaptive".to_owned(),
    };

    let mut attrs = BTreeMap::new();
    let mut events = BTreeMap::new();
    for (k, v) in &node.attrs {
        if matches!(k.as_str(), "id" | "class" | "kind" | "mode" | "title") {
            continue;
        }
        if k.starts_with("on_") {
            if let AttrValue::Literal(handler) = v {
                events.insert(k.clone(), handler.clone());
            }
        } else {
            attrs.insert(k.clone(), v.clone());
        }
    }

    let (style, hover_style, pressed_style) =
        resolve_node_styles(&node.tag, &classes, widget_id.as_deref(), sheets, tokens);

    // Reserve slot so `out` keeps strict pre-order parent-before-children ordering.
    let slot_idx = out.len();
    out.push(CompiledNode {
        id,
        tag: node.tag.clone(),
        widget_id,
        classes,
        kind,
        mode,
        text_parts: parse_template_parts(&node.text),
        attrs,
        events,
        children: Vec::with_capacity(node.children.len()),
        style,
        hover_style,
        pressed_style,
    });

    let mut child_ids = Vec::with_capacity(node.children.len());
    for child in &node.children {
        child_ids.push(compile_node(child, sheets, tokens, next_id, widget_ids, out));
    }
    out[slot_idx].children = child_ids;
    id
}

fn resolve_tokens(value: &str, tokens: &BTreeMap<String, String>) -> String {
    let mut current = value.trim().to_owned();
    for _ in 0..8 {
        if current.starts_with('$') {
            if let Some(next) = tokens.get(&current) {
                current = next.trim().to_owned();
                continue;
            }
        }
        // Also replace embedded `$token` words inside composite values (e.g., `1 solid $primary`).
        let mut changed = false;
        let mut rebuilt = String::with_capacity(current.len());
        for (idx, word) in current.split_whitespace().enumerate() {
            if idx > 0 {
                rebuilt.push(' ');
            }
            if word.starts_with('$') {
                if let Some(val) = tokens.get(word) {
                    rebuilt.push_str(val.trim());
                    changed = true;
                    continue;
                }
            }
            rebuilt.push_str(word);
        }
        current = rebuilt;
        if !changed {
            break;
        }
    }
    current
}

fn resolve_node_styles(
    tag: &str,
    classes: &[String],
    widget_id: Option<&str>,
    sheets: &[Stylesheet],
    tokens: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, BTreeMap<String, String>, BTreeMap<String, String>) {
    let mut base = BTreeMap::new();
    let mut hover = BTreeMap::new();
    let mut pressed = BTreeMap::new();

    for sheet in sheets {
        for rule in &sheet.rules {
            let sel = rule.selector.trim();
            // Conditional rules such as `@dark ...`, `@ios ...`, `@android ...` are scoped for Phase 2/3 runtime selection.
            if sel.starts_with('@') {
                continue;
            }

            let (target, pseudo) = if let Some(stripped) = sel.strip_suffix(":hover") {
                (stripped.trim(), Some("hover"))
            } else if let Some(stripped) = sel.strip_suffix(":pressed") {
                (stripped.trim(), Some("pressed"))
            } else {
                (sel, None)
            };

            let matched = if let Some(cls) = target.strip_prefix('.') {
                classes.iter().any(|c| c == cls)
            } else if let Some(id_sel) = target.strip_prefix('#') {
                widget_id == Some(id_sel)
            } else {
                target == tag
            };

            if !matched {
                continue;
            }

            let dst = match pseudo {
                Some("hover") => &mut hover,
                Some("pressed") => &mut pressed,
                _ => &mut base,
            };
            for (k, v) in &rule.declarations {
                dst.insert(k.clone(), resolve_tokens(v, tokens));
            }
        }
    }

    (base, hover, pressed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_examples_counter_with_tokens_events_and_bindings() {
        let counter_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter");
        let compiled = compile_project_screen(&counter_dir, "index").expect("compile examples/counter");

        assert_eq!(compiled.title, "Counter");
        assert_eq!(compiled.tokens.get("$primary").map(String::as_str), Some("#4f46e5"));
        assert_eq!(compiled.nodes.len(), 4);

        let col = &compiled.nodes[1];
        assert_eq!(col.tag, "Column");
        assert_eq!(col.style.get("padding").map(String::as_str), Some("24"));
        assert_eq!(col.style.get("gap").map(String::as_str), Some("16"));

        let label = &compiled.nodes[2];
        assert_eq!(label.widget_id.as_deref(), Some("count_label"));
        assert_eq!(label.style.get("font-size").map(String::as_str), Some("28"));
        assert_eq!(
            label.text_parts,
            vec![TemplatePart::Text("Count: ".to_owned()), TemplatePart::Binding("count".to_owned())]
        );

        let btn = &compiled.nodes[3];
        assert_eq!(btn.widget_id.as_deref(), Some("inc_btn"));
        assert_eq!(btn.kind.as_deref(), Some("primary"));
        assert_eq!(btn.events.get("on_tap").map(String::as_str), Some("increment"));
        assert_eq!(compiled.widget_ids.get("inc_btn"), Some(&btn.id));

        let json = serde_json::to_string(&compiled).expect("serialize JSON");
        let back: CompiledScreen = serde_json::from_str(&json).expect("deserialize JSON");
        assert_eq!(compiled, back);
    }

    #[test]
    fn resolves_chained_tokens_classes_and_pseudo_states() {
        let doc =
            check_markup("demo.adon", "<Screen title='Demo'><Button id='go' class='cta'>Go</Button></Screen>").unwrap();
        let sheet = check_style(
            "demo.adon.css",
            ":root { $brand: #2563eb; $accent: $brand; }\n.cta { background: $accent; border-radius: 10; }\n.cta:hover { background: #1d4ed8; }\n.cta:pressed { opacity: 0.9; }\n@dark { .cta { background: #000000; } }",
        )
        .unwrap();

        let screen = compile_screen(&doc, &[sheet]);
        let btn = screen.nodes.iter().find(|n| n.tag == "Button").unwrap();
        assert_eq!(btn.style.get("background").map(String::as_str), Some("#2563eb"));
        assert_eq!(btn.hover_style.get("background").map(String::as_str), Some("#1d4ed8"));
        assert_eq!(btn.pressed_style.get("opacity").map(String::as_str), Some("0.9"));
    }
}
