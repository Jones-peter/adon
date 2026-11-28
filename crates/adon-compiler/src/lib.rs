//! Compiler front-end for `.adon` markup and `.adon.css` stylesheets.
//!
//! `adon-compiler` parses and validates declarative layout and styling files
//! without ever executing Python or touching the runtime engine.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod diagnostic;
pub mod ir;
pub mod markup;
pub mod style;

pub use diagnostic::{Diagnostic, Position};
pub use ir::{compile_project_screen, compile_screen, CompiledNode, CompiledScreen};
pub use markup::{check_markup, parse_markup, parse_template_parts, AttrValue, Document, Node, TemplatePart};
pub use style::{check_style, parse_style, Rule, Stylesheet};
