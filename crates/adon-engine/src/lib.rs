//! The adon UI engine: retained scene graph, `Parley` complex-script text
//! shaping, `taffy` layout, `RenderBackend` (`wgpu` + `Vello`), and dedicated
//! engine thread.
//!
//! By invariant, `adon-engine` never imports Python or holds Python object
//! references. All external communication happens via owned channel messages.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod anim;
pub mod backend;
#[cfg(feature = "gpu")]
pub mod gpu;
pub mod layout;
pub mod scene;
pub mod text;
pub mod thread;

pub use anim::{Animator, SpringConfig, SpringState};
pub use backend::{NullRenderBackend, RenderBackend, RenderStats};
pub use layout::{compute_layout, compute_layout_with_text, LayoutCache, LayoutError, LayoutRect};
pub use scene::{
    AlignItems, Background, BoxStyle, Color, FlexDirection, FlexWrap, JustifyContent, LinearGradient, NodeId,
    PaintStyle, RenderMode, SceneNode, SceneTree, Shadow,
};
pub use text::TextEngine;
pub use thread::{EngineCommand, EngineError, EngineEvent, EngineHandle};
