//! The adon UI engine: retained scene graph, `taffy` layout, `RenderBackend`,
//! and dedicated engine thread.
//!
//! By invariant, `adon-engine` never imports Python or holds Python object
//! references. All external communication happens via owned channel messages.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod backend;
pub mod layout;
pub mod scene;
pub mod thread;

pub use backend::{NullRenderBackend, RenderBackend, RenderStats};
pub use layout::{compute_layout, LayoutError, LayoutRect};
pub use scene::{BoxStyle, FlexDirection, NodeId, RenderMode, SceneNode, SceneTree};
pub use thread::{EngineCommand, EngineError, EngineEvent, EngineHandle};
