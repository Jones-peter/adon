//! Parser and validator for `.adon.css` stylesheets.

use crate::diagnostic::{Diagnostic, Position};
use std::collections::BTreeMap;

/// A parsed `.adon.css` rule block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Selector or condition wrapper (e.g., `.card:pressed`, `@dark .card`).
    pub selector: String,
    /// Declarations inside the rule.
    pub declarations: BTreeMap<String, String>,
}

/// A parsed `.adon.css` stylesheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stylesheet {
    /// Design tokens declared in `:root`, keyed without or with `$` (e.g., `$primary`).
    pub tokens: BTreeMap<String, String>,
    /// Style rules in source order.
    pub rules: Vec<Rule>,
}

/// Parses and validates `.adon.css` source text.
pub fn check_style(file: &str, src: &str) -> Result<Stylesheet, Vec<Diagnostic>> {
    parse_style(file, src)
}

/// Parses `.adon.css` tokens, selectors, pseudo-states, and platform/theme conditions.
pub fn parse_style(file: &str, src: &str) -> Result<Stylesheet, Vec<Diagnostic>> {
    let mut parser = StyleParser::new(file, src);
    let sheet = parser.parse();
    if parser.errors.is_empty() {
        Ok(sheet)
    } else {
        Err(parser.errors)
    }
}

struct StyleParser<'a> {
    file: &'a str,
    src: &'a str,
    idx: usize,
    line: usize,
    col: usize,
    errors: Vec<Diagnostic>,
}

impl<'a> StyleParser<'a> {
    fn new(file: &'a str, src: &'a str) -> Self {
        Self { file, src, idx: 0, line: 1, col: 1, errors: Vec::new() }
    }

    fn pos(&self) -> Position {
        Position::new(self.line, self.col)
    }

    fn eof(&self) -> bool {
        self.idx >= self.src.len()
    }

    fn rem(&self) -> &'a str {
        &self.src[self.idx..]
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

    fn skip_ws_and_comments(&mut self) {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if self.rem().starts_with("/*") {
                let start = self.pos();
                self.bump();
                self.bump();
                while !self.eof() && !self.rem().starts_with("*/") {
                    self.bump();
                }
                if self.rem().starts_with("*/") {
                    self.bump();
                    self.bump();
                } else {
                    self.errors.push(Diagnostic::new(self.file, start, "unterminated CSS comment"));
                }
            } else {
                break;
            }
        }
    }

    fn parse(&mut self) -> Stylesheet {
        let mut sheet = Stylesheet { tokens: BTreeMap::new(), rules: Vec::new() };
        self.parse_block_list(None, &mut sheet);
        sheet
    }

    fn parse_block_list(&mut self, prefix: Option<&str>, sheet: &mut Stylesheet) {
        loop {
            self.skip_ws_and_comments();
            if self.eof() || self.peek() == Some('}') {
                break;
            }
            let start = self.pos();
            let mut header = String::new();
            while let Some(ch) = self.peek() {
                if ch == '{' || ch == '}' {
                    break;
                }
                if self.rem().starts_with("/*") {
                    self.skip_ws_and_comments();
                    continue;
                }
                header.push(ch);
                self.bump();
            }
            let header = header.trim().to_owned();
            if self.peek() != Some('{') {
                self.errors.push(Diagnostic::new(self.file, start, format!("expected `{{` after `{header}`")));
                break;
            }
            self.bump(); // '{'

            if header.starts_with('@') {
                let full_prefix = match prefix {
                    Some(p) => format!("{p} {header}"),
                    None => header,
                };
                self.parse_block_list(Some(&full_prefix), sheet);
                self.skip_ws_and_comments();
                if self.peek() == Some('}') {
                    self.bump();
                } else {
                    self.errors.push(Diagnostic::new(self.file, start, format!("unclosed block `{full_prefix}`")));
                }
            } else {
                let decls = self.parse_declarations(start);
                if header == ":root" && prefix.is_none() {
                    for (k, v) in decls {
                        sheet.tokens.insert(k, v);
                    }
                } else {
                    let selector = match prefix {
                        Some(p) => format!("{p} {header}"),
                        None => header,
                    };
                    sheet.rules.push(Rule { selector, declarations: decls });
                }
            }
        }
    }

    fn parse_declarations(&mut self, block_start: Position) -> BTreeMap<String, String> {
        let mut decls = BTreeMap::new();
        loop {
            self.skip_ws_and_comments();
            if self.eof() {
                self.errors.push(Diagnostic::new(self.file, block_start, "unclosed style rule block; missing `}`"));
                break;
            }
            if self.peek() == Some('}') {
                self.bump();
                break;
            }
            let decl_pos = self.pos();
            let mut raw_decl = String::new();
            while let Some(ch) = self.peek() {
                if ch == ';' || ch == '}' {
                    break;
                }
                if self.rem().starts_with("/*") {
                    self.skip_ws_and_comments();
                    continue;
                }
                raw_decl.push(ch);
                self.bump();
            }
            if self.peek() == Some(';') {
                self.bump();
            }
            let trimmed = raw_decl.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some((prop_raw, val_raw)) = trimmed.split_once(':') else {
                self.errors.push(Diagnostic::new(
                    self.file,
                    decl_pos,
                    format!("invalid style declaration `{trimmed}` (expected `property: value;`)"),
                ));
                continue;
            };
            let prop = prop_raw.trim();
            let val = val_raw.trim();

            if prop.eq_ignore_ascii_case("float") {
                self.errors.push(
                    Diagnostic::new(self.file, decl_pos, "`float` is not supported in `.adon.css`")
                        .with_help("use flexbox layout (`<Row>`, `<Column>`, `gap`, `align`) instead"),
                );
                continue;
            }
            if val.to_ascii_lowercase().contains("!important") {
                self.errors.push(
                    Diagnostic::new(self.file, decl_pos, "`!important` is forbidden in `.adon.css`")
                        .with_help("keep styles flat or override using a specific class or theme rule"),
                );
                continue;
            }
            decls.insert(prop.to_owned(), val.to_owned());
        }
        decls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tokens_rules_states_and_platform_blocks() {
        let src = r#"
:root {
  $primary: #4f46e5;
  $radius: 12;
}
.card {
  padding: 16;
  border-radius: $radius;
}
.card:pressed {
  scale: 0.98;
}
@dark {
  .card {
    background: #1c1c24;
  }
}
@ios {
  .card {
    shadow: none;
  }
}
"#;
        let sheet = check_style("styles/global.adon.css", src).expect("valid .adon.css");
        assert_eq!(sheet.tokens.get("$primary").map(String::as_str), Some("#4f46e5"));
        assert_eq!(sheet.rules.len(), 4);
        assert_eq!(sheet.rules[2].selector, "@dark .card");
        assert_eq!(sheet.rules[3].selector, "@ios .card");
    }

    #[test]
    fn rejects_important_and_float() {
        let src = ".bad { float: left; color: red !important; }";
        let errs = check_style("bad.adon.css", src).unwrap_err();
        assert_eq!(errs.len(), 2);
        assert!(errs[0].to_string().contains("float"));
        assert!(errs[1].to_string().contains("!important"));
    }

    #[test]
    fn handles_unclosed_blocks_without_panicking() {
        let errs = check_style("unclosed.adon.css", ".card { padding: 12;").unwrap_err();
        assert!(!errs.is_empty());
    }
}
