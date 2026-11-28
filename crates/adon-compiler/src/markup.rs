//! Parser and validator for `.adon` layout markup.

use crate::diagnostic::{Diagnostic, Position};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use strsim::levenshtein;

/// Built-in UI components recognized by the Phase 0–2 compiler.
pub const KNOWN_COMPONENTS: &[&str] = &[
    "Screen",
    "Component",
    "Column",
    "Row",
    "Split",
    "Stack",
    "Tabs",
    "Tab",
    "Drawer",
    "Text",
    "Button",
    "TextField",
    "PasswordField",
    "SearchField",
    "Card",
    "List",
    "Image",
    "Switch",
    "Checkbox",
    "Dialog",
    "Sheet",
    "EmptyState",
    "Link",
    "ScrollView",
    "VideoPlayer",
    "MapView",
    "Chart",
];

/// Lowercase structural directives permitted inside `.adon` files.
pub const KNOWN_DIRECTIVES: &[&str] = &["if", "else", "for", "slot", "empty", "await", "item"];

/// A segment inside a mixed attribute or text template such as `class='badge {tone}'`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemplatePart {
    /// Literal text segment.
    Text(String),
    /// Parsed binding identifier or expression inside `{...}`.
    Binding(String),
}

/// Value attached to an `.adon` element attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttrValue {
    /// Static string literal, e.g. `kind='primary'`.
    Literal(String),
    /// Single whole-value binding, e.g. `loading='{sign_in.running}'`.
    Binding(String),
    /// Mixed literal + binding string, e.g. `class='badge {tone}'`.
    Template(Vec<TemplatePart>),
}

/// A single parsed element node in an `.adon` document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Tag name (PascalCase component, lowercase directive, or `prefix:Tag`).
    pub tag: String,
    /// Element attributes sorted deterministically by key.
    pub attrs: BTreeMap<String, AttrValue>,
    /// Child elements.
    pub children: Vec<Node>,
    /// Direct text content inside this element.
    pub text: String,
    /// Source position of the opening `<`.
    pub pos: Position,
}

/// A parsed `.adon` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// Top-level root nodes (normally a single `<Screen>` or `<Component>`).
    pub roots: Vec<Node>,
}

impl Document {
    /// Collects all `id='...'` attribute values across the document in traversal order.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        fn walk(node: &Node, out: &mut Vec<String>) {
            if let Some(AttrValue::Literal(id)) = node.attrs.get("id") {
                out.push(id.clone());
            }
            for child in &node.children {
                walk(child, out);
            }
        }
        let mut out = Vec::new();
        for root in &self.roots {
            walk(root, &mut out);
        }
        out
    }
}

/// Parses `.adon` markup into a [`Document`], returning structured diagnostics on syntax errors.
pub fn parse_markup(file: &str, src: &str) -> Result<Document, Vec<Diagnostic>> {
    let mut parser = Parser::new(file, src);
    let roots = parser.parse_nodes(None);
    if parser.errors.is_empty() {
        Ok(Document { roots })
    } else {
        Err(parser.errors)
    }
}

/// Parses and validates `.adon` markup (component names, `<script>`/`<style>` ban, duplicate IDs).
pub fn check_markup(file: &str, src: &str) -> Result<Document, Vec<Diagnostic>> {
    let doc = parse_markup(file, src)?;
    let mut errors = Vec::new();
    let mut seen_ids = HashSet::new();

    if doc.roots.is_empty() {
        errors.push(
            Diagnostic::new(file, Position::new(1, 1), "empty `.adon` file")
                .with_help("start with `<Screen title='Home'>...</Screen>` or `<Component>`"),
        );
        return Err(errors);
    }

    for node in &doc.roots {
        validate_node(file, node, &mut seen_ids, &mut errors);
    }

    if errors.is_empty() {
        Ok(doc)
    } else {
        Err(errors)
    }
}

fn validate_node(file: &str, node: &Node, seen_ids: &mut HashSet<String>, errors: &mut Vec<Diagnostic>) {
    let tag = node.tag.as_str();

    if tag.eq_ignore_ascii_case("script") {
        errors.push(
            Diagnostic::new(file, node.pos, "`<script>` blocks are forbidden in `.adon` markup")
                .with_help("markup holds structure only; move logic into the paired `.py` file"),
        );
    } else if tag.eq_ignore_ascii_case("style") {
        errors.push(
            Diagnostic::new(file, node.pos, "`<style>` blocks are forbidden in `.adon` markup")
                .with_help("move styles into a `.adon.css` file"),
        );
    } else if !is_valid_tag(tag) {
        let mut diag = Diagnostic::new(file, node.pos, format!("`{tag}` is not a known component or directive"));
        if let Some(suggestion) = suggest_tag(tag) {
            diag = diag.with_help(format!("did you mean `{suggestion}`?"));
        }
        errors.push(diag);
    }

    if let Some(id_val) = node.attrs.get("id") {
        match id_val {
            AttrValue::Literal(id) if !id.is_empty() => {
                if !seen_ids.insert(id.clone()) {
                    errors.push(
                        Diagnostic::new(file, node.pos, format!("duplicate widget id `{id}`"))
                            .with_help("each `id` in a screen or component must be unique"),
                    );
                }
            }
            _ => {
                errors.push(
                    Diagnostic::new(file, node.pos, "`id` attribute must be a non-empty literal string")
                        .with_help("use a static identifier such as `id='email'`"),
                );
            }
        }
    }

    for child in &node.children {
        validate_node(file, child, seen_ids, errors);
    }
}

fn is_valid_tag(tag: &str) -> bool {
    if KNOWN_COMPONENTS.contains(&tag) || KNOWN_DIRECTIVES.contains(&tag) {
        return true;
    }
    if let Some((prefix, component)) = tag.split_once(':') {
        return !prefix.is_empty()
            && !component.is_empty()
            && prefix.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            && component.chars().next().is_some_and(|c| c.is_ascii_uppercase());
    }
    false
}

fn suggest_tag(tag: &str) -> Option<&'static str> {
    let lower = tag.to_ascii_lowercase();
    let mut best: Option<(usize, &'static str)> = None;
    for &candidate in KNOWN_COMPONENTS.iter().chain(KNOWN_DIRECTIVES.iter()) {
        let dist = levenshtein(&lower, &candidate.to_ascii_lowercase());
        if dist <= 2 && best.is_none_or(|(b, _)| dist < b) {
            best = Some((dist, candidate));
        }
    }
    best.map(|(_, s)| s)
}

/// Splits text containing `{expr}` placeholders into ordered [`TemplatePart`] segments.
#[must_use]
pub fn parse_template_parts(raw: &str) -> Vec<TemplatePart> {
    if !raw.contains('{') {
        return if raw.is_empty() { Vec::new() } else { vec![TemplatePart::Text(raw.to_owned())] };
    }
    let mut parts = Vec::new();
    let mut rest = raw;
    while let Some(open) = rest.find('{') {
        if open > 0 {
            parts.push(TemplatePart::Text(rest[..open].to_owned()));
        }
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            parts.push(TemplatePart::Binding(after_open[..close].trim().to_owned()));
            rest = &after_open[close + 1..];
        } else {
            parts.push(TemplatePart::Text(rest[open..].to_owned()));
            rest = "";
            break;
        }
    }
    if !rest.is_empty() {
        parts.push(TemplatePart::Text(rest.to_owned()));
    }
    parts
}

fn parse_attr_value(raw: &str) -> AttrValue {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') && trimmed[1..trimmed.len() - 1].find(['{', '}']).is_none() {
        return AttrValue::Binding(trimmed[1..trimmed.len() - 1].trim().to_owned());
    }
    if !raw.contains('{') {
        return AttrValue::Literal(raw.to_owned());
    }
    AttrValue::Template(parse_template_parts(raw))
}

struct Parser<'a> {
    file: &'a str,
    src: &'a str,
    idx: usize,
    line: usize,
    col: usize,
    errors: Vec<Diagnostic>,
}

impl<'a> Parser<'a> {
    fn new(file: &'a str, src: &'a str) -> Self {
        Self { file, src, idx: 0, line: 1, col: 1, errors: Vec::new() }
    }

    fn pos(&self) -> Position {
        Position::new(self.line, self.col)
    }

    fn rem(&self) -> &'a str {
        &self.src[self.idx..]
    }

    fn eof(&self) -> bool {
        self.idx >= self.src.len()
    }

    fn peek(&self) -> Option<char> {
        self.rem().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.idx += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn skip_comment_if_present(&mut self) -> bool {
        if !self.rem().starts_with("<!--") {
            return false;
        }
        let start = self.pos();
        for _ in 0..4 {
            self.bump();
        }
        while !self.eof() && !self.rem().starts_with("-->") {
            self.bump();
        }
        if self.rem().starts_with("-->") {
            for _ in 0..3 {
                self.bump();
            }
        } else {
            self.errors.push(Diagnostic::new(self.file, start, "unterminated HTML/XML comment"));
        }
        true
    }

    fn parse_nodes(&mut self, closing_parent: Option<&str>) -> Vec<Node> {
        let mut nodes = Vec::new();
        loop {
            self.skip_ws();
            if self.eof() {
                if let Some(parent) = closing_parent {
                    self.errors.push(
                        Diagnostic::new(self.file, self.pos(), format!("unclosed `<{parent}>` element"))
                            .with_help(format!("add `</{parent}>`")),
                    );
                }
                break;
            }
            if self.skip_comment_if_present() {
                continue;
            }
            if self.rem().starts_with("</") {
                break;
            }
            if self.peek() == Some('<') {
                if let Some(node) = self.parse_element() {
                    nodes.push(node);
                }
            } else {
                // Unexpected top-level text outside parent is consumed safely.
                while !self.eof() && self.peek() != Some('<') {
                    self.bump();
                }
            }
        }
        nodes
    }

    fn parse_element(&mut self) -> Option<Node> {
        let start = self.pos();
        self.bump(); // '<'
        let tag = self.parse_name();
        if tag.is_empty() {
            self.errors.push(Diagnostic::new(self.file, start, "expected tag name after `<`"));
            while !self.eof() && self.peek() != Some('>') {
                self.bump();
            }
            self.bump();
            return None;
        }

        let mut attrs = BTreeMap::new();
        loop {
            self.skip_ws();
            if self.eof() {
                self.errors.push(Diagnostic::new(self.file, start, format!("unterminated opening tag `<{tag}>`")));
                return None;
            }
            if self.rem().starts_with("/>") {
                self.bump();
                self.bump();
                return Some(Node { tag, attrs, children: Vec::new(), text: String::new(), pos: start });
            }
            if self.peek() == Some('>') {
                self.bump();
                break;
            }
            let attr_pos = self.pos();
            let key = self.parse_name();
            if key.is_empty() {
                self.errors.push(Diagnostic::new(
                    self.file,
                    attr_pos,
                    format!("unexpected character `{}` inside `<{tag}>`", self.peek().unwrap_or(' ')),
                ));
                self.bump();
                continue;
            }
            self.skip_ws();
            if self.peek() != Some('=') {
                self.errors.push(
                    Diagnostic::new(
                        self.file,
                        attr_pos,
                        format!("attribute `{key}` in `<{tag}>` is missing `=` and a quoted value"),
                    )
                    .with_help(format!("write `{key}='...'`")),
                );
                continue;
            }
            self.bump(); // '='
            self.skip_ws();
            let quote = match self.peek() {
                Some(q @ ('\'' | '"')) => {
                    self.bump();
                    q
                }
                _ => {
                    self.errors.push(
                        Diagnostic::new(
                            self.file,
                            self.pos(),
                            format!("attribute `{key}` value must be wrapped in single or double quotes"),
                        )
                        .with_help(format!("use `{key}='value'`")),
                    );
                    while !self.eof()
                        && !self.peek().is_some_and(char::is_whitespace)
                        && self.peek() != Some('>')
                        && !self.rem().starts_with("/>")
                    {
                        self.bump();
                    }
                    continue;
                }
            };
            let mut raw = String::new();
            let mut closed = false;
            while let Some(ch) = self.bump() {
                if ch == quote {
                    closed = true;
                    break;
                }
                raw.push(ch);
            }
            if !closed {
                self.errors.push(Diagnostic::new(
                    self.file,
                    attr_pos,
                    format!("unterminated string literal for attribute `{key}`"),
                ));
                return None;
            }
            attrs.insert(key, parse_attr_value(&raw));
        }

        // Parse children + text until matching </tag>
        let mut children = Vec::new();
        let mut text = String::new();
        loop {
            if self.eof() {
                self.errors.push(
                    Diagnostic::new(self.file, start, format!("unclosed `<{tag}>` element"))
                        .with_help(format!("add `</{tag}>`")),
                );
                break;
            }
            if self.skip_comment_if_present() {
                continue;
            }
            if self.rem().starts_with("</") {
                let close_pos = self.pos();
                self.bump();
                self.bump();
                self.skip_ws();
                let close_name = self.parse_name();
                self.skip_ws();
                if self.peek() == Some('>') {
                    self.bump();
                }
                if close_name != tag {
                    self.errors.push(
                        Diagnostic::new(
                            self.file,
                            close_pos,
                            format!("mismatched closing tag `</{close_name}>` for `<{tag}>`"),
                        )
                        .with_help(format!("expected `</{tag}>`")),
                    );
                }
                break;
            }
            if self.peek() == Some('<') {
                if let Some(child) = self.parse_element() {
                    children.push(child);
                }
            } else if let Some(ch) = self.bump() {
                text.push(ch);
            }
        }

        Some(Node { tag, attrs, children, text: text.trim().to_owned(), pos: start })
    }

    fn parse_name(&mut self) -> String {
        let mut name = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == ':' {
                name.push(ch);
                self.bump();
            } else {
                break;
            }
        }
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_screen_with_ids_and_tamil_text() {
        let src = r#"
<Screen title='வணக்கம்'>
  <Column class='page {tone}'>
    <Text id='greeting'>வணக்கம், {user.name}</Text>
    <Button id='go_btn' loading='{save.running}' on_tap='save' />
  </Column>
</Screen>
"#;
        let doc = check_markup("screens/home.adon", src).expect("should parse and validate");
        assert_eq!(doc.ids(), vec!["greeting", "go_btn"]);
        let col = &doc.roots[0].children[0];
        assert!(matches!(col.attrs.get("class"), Some(AttrValue::Template(_))));
        let btn = &col.children[1];
        assert_eq!(btn.attrs.get("loading"), Some(&AttrValue::Binding("save.running".to_owned())));
    }

    #[test]
    fn rejects_script_and_style_tags() {
        let src = "<Screen><script>alert(1)</script><style>.a{}</style></Screen>";
        let errs = check_markup("bad.adon", src).unwrap_err();
        assert_eq!(errs.len(), 2);
        assert!(errs[0].to_string().contains("<script>"));
        assert!(errs[1].to_string().contains("<style>"));
    }

    #[test]
    fn suggests_close_component_name() {
        let src = "<Screen><Buton id='ok'>Tap</Buton></Screen>";
        let errs = check_markup("screens/login.adon", src).unwrap_err();
        assert_eq!(errs.len(), 1);
        let msg = errs[0].to_string();
        assert!(msg.contains("screens/login.adon: error at 1:9"));
        assert!(msg.contains("did you mean `Button`?"));
    }

    #[test]
    fn allows_prefixed_package_components_and_directives() {
        let src = "<Screen><if when='{ready}'><kit:Calendar id='cal' /></if></Screen>";
        let doc = check_markup("screens/cal.adon", src).expect("prefixed tag valid");
        assert_eq!(doc.ids(), vec!["cal"]);
    }

    #[test]
    fn rejects_duplicate_ids() {
        let src = "<Screen><Text id='dup'>A</Text><Text id='dup'>B</Text></Screen>";
        let errs = check_markup("dup.adon", src).unwrap_err();
        assert!(errs[0].to_string().contains("duplicate widget id `dup`"));
    }

    #[test]
    fn handles_malformed_input_without_panicking() {
        for bad in ["", "<", "<Screen", "<Screen id=unquoted>", "<Screen></Wrong>"] {
            let _ = check_markup("bad.adon", bad);
        }
    }
}
