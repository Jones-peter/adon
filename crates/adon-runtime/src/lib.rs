//! Message-only bridge connecting Python runtime state to `adon-engine`.
//!
//! By invariant (`ADR-0002`), no shared mutable state or Python callbacks cross
//! into the Rust engine thread; only owned versioned patches and UI events flow
//! across channels.

#![deny(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "python")]
#[allow(unsafe_code)]
pub mod py_bridge;
pub mod scene_builder;

#[cfg(feature = "python")]
pub use py_bridge::{apply_patches_to_tree, BridgeError, LiveAppSession, WakeCallback};
pub use scene_builder::build_scene_tree;

use adon_engine::{EngineCommand, EngineError, EngineEvent, EngineHandle, NodeId, SceneTree};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

/// Current binary/wire patch protocol version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Returns the runtime crate version string.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// A single UI state delta emitted by the Python runtime toward the Rust engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Patch {
    /// Updates a widget's visible text.
    SetText {
        /// Target widget node ID.
        id: NodeId,
        /// Updated text string.
        text: String,
    },
    /// Shows or hides a widget node.
    SetVisible {
        /// Target widget node ID.
        id: NodeId,
        /// New visibility.
        visible: bool,
    },
    /// Enables or disables an interactive widget node.
    SetEnabled {
        /// Target widget node ID.
        id: NodeId,
        /// Enabled flag.
        enabled: bool,
    },
    /// Sets node opacity encoded in thousandths (`0..=1000`).
    SetOpacity {
        /// Target widget node ID.
        id: NodeId,
        /// Opacity in `[0, 1000]`.
        opacity_milli: u16,
    },
    /// Records a route transition for navigation integration.
    Navigate {
        /// Target route path.
        path: String,
    },
}

/// Ordered user/platform event flowing from `adon-engine` to Python `AppLoop`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiEvent {
    /// Tap/click on a widget.
    Tap {
        /// Target widget ID.
        id: NodeId,
    },
    /// Text input update from a native or custom text field.
    Input {
        /// Target widget ID.
        id: NodeId,
        /// Current text buffer.
        value: String,
    },
    /// System back gesture or hardware back button press.
    Back,
}

/// Collects rapid state mutations and coalesces duplicate updates per frame.
#[derive(Debug, Default)]
pub struct PatchBatch {
    texts: BTreeMap<NodeId, String>,
    visibilities: BTreeMap<NodeId, bool>,
    enabled: BTreeMap<NodeId, bool>,
    opacities: BTreeMap<NodeId, u16>,
    navigations: Vec<String>,
}

impl PatchBatch {
    /// Creates an empty batch.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes a patch into the batch, coalescing repeated mutations on the same node.
    pub fn push(&mut self, patch: Patch) {
        match patch {
            Patch::SetText { id, text } => {
                self.texts.insert(id, text);
            }
            Patch::SetVisible { id, visible } => {
                self.visibilities.insert(id, visible);
            }
            Patch::SetEnabled { id, enabled } => {
                self.enabled.insert(id, enabled);
            }
            Patch::SetOpacity { id, opacity_milli } => {
                self.opacities.insert(id, opacity_milli.min(1000));
            }
            Patch::Navigate { path } => {
                self.navigations.push(path);
            }
        }
    }

    /// Returns true if no coalesced patches are pending.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
            && self.visibilities.is_empty()
            && self.enabled.is_empty()
            && self.opacities.is_empty()
            && self.navigations.is_empty()
    }

    /// Consumes the batch into a minimal, coalesced sequence of [`Patch`] items.
    #[must_use]
    pub fn drain_coalesced(self) -> Vec<Patch> {
        let mut out = Vec::with_capacity(
            self.texts.len()
                + self.visibilities.len()
                + self.enabled.len()
                + self.opacities.len()
                + self.navigations.len(),
        );
        for (id, text) in self.texts {
            out.push(Patch::SetText { id, text });
        }
        for (id, visible) in self.visibilities {
            out.push(Patch::SetVisible { id, visible });
        }
        for (id, enabled) in self.enabled {
            out.push(Patch::SetEnabled { id, enabled });
        }
        for (id, opacity_milli) in self.opacities {
            out.push(Patch::SetOpacity { id, opacity_milli });
        }
        for path in self.navigations {
            out.push(Patch::Navigate { path });
        }
        out
    }
}

/// Owns the engine handle and dispatches coalesced patch batches.
pub struct RuntimeBridge {
    engine: EngineHandle,
}

impl RuntimeBridge {
    /// Starts a new [`RuntimeBridge`] backed by a dedicated `"adon-engine"` thread.
    pub fn start() -> std::io::Result<Self> {
        Ok(Self { engine: EngineHandle::spawn()? })
    }

    /// Mounts a [`SceneTree`] on the engine thread.
    pub fn mount(&self, tree: SceneTree) -> Result<(), EngineError> {
        self.engine.send(EngineCommand::Mount(tree))
    }

    /// Flushes a coalesced [`PatchBatch`] and triggers a layout pass.
    pub fn flush(&self, batch: PatchBatch, width: f32, height: f32) -> Result<(), EngineError> {
        for patch in batch.drain_coalesced() {
            match patch {
                Patch::SetText { id, text } => {
                    self.engine.send(EngineCommand::UpdateText { id, text })?;
                }
                Patch::SetVisible { id, visible } => {
                    self.engine.send(EngineCommand::SetVisible { id, visible })?;
                }
                Patch::SetEnabled { .. } | Patch::SetOpacity { .. } | Patch::Navigate { .. } => {}
            }
        }
        self.engine.send(EngineCommand::ComputeLayout { width, height })
    }

    /// Waits for the next [`EngineEvent`] from the engine thread.
    pub fn next_event(&self, timeout: Duration) -> Result<EngineEvent, EngineError> {
        self.engine.recv_timeout(timeout)
    }

    /// Cleanly shuts down the underlying engine thread.
    pub fn shutdown(&mut self) {
        self.engine.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adon_engine::SceneNode;

    #[test]
    fn coalesces_repeated_patches_per_frame() {
        let mut batch = PatchBatch::new();
        for i in 0..1000 {
            batch.push(Patch::SetText { id: NodeId(10), text: format!("Count: {i}") });
        }
        batch.push(Patch::SetVisible { id: NodeId(10), visible: false });
        batch.push(Patch::SetVisible { id: NodeId(10), visible: true });

        let coalesced = batch.drain_coalesced();
        assert_eq!(coalesced.len(), 2);
        assert_eq!(coalesced[0], Patch::SetText { id: NodeId(10), text: "Count: 999".to_owned() });
        assert_eq!(coalesced[1], Patch::SetVisible { id: NodeId(10), visible: true });
    }

    #[test]
    fn bridge_flushes_batch_and_receives_layout() {
        let mut bridge = RuntimeBridge::start().expect("start bridge");
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Screen");
        root.style.width = Some(390.0);
        root.style.height = Some(844.0);
        tree.insert(root);

        bridge.mount(tree).unwrap();
        let mut batch = PatchBatch::new();
        batch.push(Patch::SetText { id: NodeId(1), text: "Ready".to_owned() });
        bridge.flush(batch, 390.0, 844.0).unwrap();

        match bridge.next_event(Duration::from_secs(2)).unwrap() {
            EngineEvent::LayoutReady { rects, .. } => {
                assert_eq!(rects[&NodeId(1)].width, 390.0);
            }
            other => panic!("unexpected event: {other:?}"),
        }
        bridge.shutdown();
    }
}
