//! Dedicated OS thread owning the retained scene and layout pass.

use crate::backend::{NullRenderBackend, RenderBackend, RenderStats};
use crate::layout::{compute_layout_with_text, LayoutRect};
use crate::scene::{NodeId, SceneTree};
use crate::text::TextEngine;
use crossbeam_channel::{unbounded, Receiver, RecvTimeoutError, Sender};
use std::collections::HashMap;
use std::thread::{self, JoinHandle};
use std::time::Duration;
use thiserror::Error;

/// Owned commands sent to the engine thread.
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Replaces the current retained scene tree.
    Mount(SceneTree),
    /// Updates a node's text content.
    UpdateText {
        /// Target node identifier.
        id: NodeId,
        /// Replacement text.
        text: String,
    },
    /// Updates a node's visibility.
    SetVisible {
        /// Target node identifier.
        id: NodeId,
        /// New visibility state.
        visible: bool,
    },
    /// Runs `taffy` + `Parley` layout and a render pass for the given viewport size.
    ComputeLayout {
        /// Viewport width in logical pixels.
        width: f32,
        /// Viewport height in logical pixels.
        height: f32,
    },
    /// Round-trip ordering probe.
    Ping(u64),
    /// Requests clean thread termination.
    Shutdown,
}

/// Owned events emitted back from the engine thread.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineEvent {
    /// Emitted after layout + render completes.
    LayoutReady {
        /// Computed rectangles for visible nodes.
        rects: HashMap<NodeId, LayoutRect>,
        /// Frame statistics from the active [`RenderBackend`].
        stats: RenderStats,
    },
    /// Response to [`EngineCommand::Ping`].
    Pong(u64),
    /// Non-fatal engine error.
    Error(String),
    /// Final event emitted right before the engine thread exits.
    Stopped,
}

/// Errors interacting with a running [`EngineHandle`].
#[derive(Debug, Error)]
pub enum EngineError {
    /// Engine thread channel closed.
    #[error("engine thread is no longer running")]
    Disconnected,
    /// Timed out waiting for an engine event.
    #[error("timed out waiting for engine response")]
    Timeout,
}

/// Handle controlling the dedicated `"adon-engine"` OS thread.
pub struct EngineHandle {
    tx: Sender<EngineCommand>,
    rx: Receiver<EngineEvent>,
    join: Option<JoinHandle<()>>,
}

impl EngineHandle {
    /// Spawns the dedicated `"adon-engine"` thread using [`NullRenderBackend`].
    pub fn spawn() -> std::io::Result<Self> {
        let (cmd_tx, cmd_rx) = unbounded::<EngineCommand>();
        let (evt_tx, evt_rx) = unbounded::<EngineEvent>();

        let join = thread::Builder::new().name("adon-engine".to_owned()).spawn(move || engine_loop(cmd_rx, evt_tx))?;

        Ok(Self { tx: cmd_tx, rx: evt_rx, join: Some(join) })
    }

    /// Sends a command to the engine thread without blocking on execution.
    pub fn send(&self, cmd: EngineCommand) -> Result<(), EngineError> {
        self.tx.send(cmd).map_err(|_| EngineError::Disconnected)
    }

    /// Waits up to `timeout` for the next [`EngineEvent`].
    pub fn recv_timeout(&self, timeout: Duration) -> Result<EngineEvent, EngineError> {
        self.rx.recv_timeout(timeout).map_err(|e| match e {
            RecvTimeoutError::Timeout => EngineError::Timeout,
            RecvTimeoutError::Disconnected => EngineError::Disconnected,
        })
    }

    /// Deterministically shuts down the engine thread and joins it (idempotent).
    pub fn shutdown(&mut self) {
        if let Some(handle) = self.join.take() {
            let _ = self.tx.send(EngineCommand::Shutdown);
            let _ = handle.join();
        }
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn engine_loop(rx: Receiver<EngineCommand>, tx: Sender<EngineEvent>) {
    let mut tree = SceneTree::new();
    let mut text_engine = TextEngine::new();
    let mut backend = NullRenderBackend::default();

    while let Ok(cmd) = rx.recv() {
        match cmd {
            EngineCommand::Mount(new_tree) => {
                tree = new_tree;
            }
            EngineCommand::UpdateText { id, text } => {
                tree.set_text(id, text);
            }
            EngineCommand::SetVisible { id, visible } => {
                tree.set_visible(id, visible);
            }
            EngineCommand::ComputeLayout { width, height } => {
                match compute_layout_with_text(&tree, &mut text_engine, width, height) {
                    Ok(rects) => match backend.render(&tree, &rects) {
                        Ok(stats) => {
                            tree.dirty = false;
                            let _ = tx.send(EngineEvent::LayoutReady { rects, stats });
                        }
                        Err(err) => {
                            let _ = tx.send(EngineEvent::Error(err));
                        }
                    },
                    Err(err) => {
                        let _ = tx.send(EngineEvent::Error(err.to_string()));
                    }
                }
            }
            EngineCommand::Ping(seq) => {
                let _ = tx.send(EngineEvent::Pong(seq));
            }
            EngineCommand::Shutdown => {
                let _ = tx.send(EngineEvent::Stopped);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{BoxStyle, FlexDirection, SceneNode};

    #[test]
    fn preserves_fifo_ordering_computes_layout_and_shuts_down_cleanly() {
        let mut engine = EngineHandle::spawn().expect("spawn engine thread");

        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "Column");
        root.style = BoxStyle {
            width: Some(360.0),
            height: Some(640.0),
            padding: 12.0,
            gap: 8.0,
            direction: FlexDirection::Column,
            ..BoxStyle::default()
        };
        root.children = vec![NodeId(2)];
        let mut btn = SceneNode::new(NodeId(2), "Button");
        btn.style.height = Some(48.0);
        tree.insert(root);
        tree.insert(btn);

        engine.send(EngineCommand::Ping(1)).unwrap();
        engine.send(EngineCommand::Mount(tree)).unwrap();
        engine.send(EngineCommand::UpdateText { id: NodeId(2), text: "Tap me".to_owned() }).unwrap();
        engine.send(EngineCommand::ComputeLayout { width: 360.0, height: 640.0 }).unwrap();
        engine.send(EngineCommand::Ping(2)).unwrap();

        assert_eq!(engine.recv_timeout(Duration::from_secs(2)).unwrap(), EngineEvent::Pong(1));
        match engine.recv_timeout(Duration::from_secs(2)).unwrap() {
            EngineEvent::LayoutReady { rects, stats } => {
                assert_eq!(rects[&NodeId(2)].y, 12.0);
                assert_eq!(stats.nodes_drawn, 2);
                assert_eq!(stats.frame_index, 1);
            }
            other => panic!("unexpected event: {other:?}"),
        }
        assert_eq!(engine.recv_timeout(Duration::from_secs(2)).unwrap(), EngineEvent::Pong(2));

        engine.shutdown();
        assert_eq!(engine.recv_timeout(Duration::from_secs(2)).unwrap(), EngineEvent::Stopped);
        // Idempotent second shutdown must not panic.
        engine.shutdown();
    }
}
