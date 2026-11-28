//! Embedded CPython bridge powered by `PyO3`, keeping Python strictly off the render thread.

use crate::scene_builder::build_scene_tree;
use crate::{Patch, PatchBatch, UiEvent};
use adon_compiler::{compile_project_screen, CompiledScreen};
use adon_engine::{NodeId, SceneTree};
use crossbeam_channel::{unbounded, Receiver, Sender};
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;
use thiserror::Error;

/// Callback invoked whenever Python emits a non-empty [`PatchBatch`].
pub type WakeCallback = Arc<dyn Fn() + Send + Sync>;

/// Errors starting or running a [`LiveAppSession`].
#[derive(Debug, Error)]
pub enum BridgeError {
    /// `.adon` or `.adon.css` compilation failed.
    #[error("compile error: {0}")]
    Compile(String),
    /// Python runtime or `ScreenHost` failed to initialize.
    #[error("python bridge error: {0}")]
    Python(String),
}

enum BridgeCmd {
    Ui(UiEvent),
    Shutdown,
}

#[pyclass]
struct PyPatchSink {
    tx: Sender<Vec<Patch>>,
    wake: Option<WakeCallback>,
}

#[pymethods]
impl PyPatchSink {
    fn send_patches(&self, patches: &Bound<'_, PyList>) -> PyResult<()> {
        let mut out = Vec::with_capacity(patches.len());
        for item in patches.iter() {
            let tuple = item.downcast::<PyTuple>()?;
            if tuple.len() < 3 {
                continue;
            }
            let kind: String = tuple.get_item(0)?.extract()?;
            let id_raw: u64 = tuple.get_item(1)?.extract()?;
            let id = NodeId(id_raw);
            let val_item = tuple.get_item(2)?;

            match kind.as_str() {
                "set_text" => {
                    let text: String = val_item.extract()?;
                    out.push(Patch::SetText { id, text });
                }
                "set_visible" => {
                    let visible: bool = val_item.extract()?;
                    out.push(Patch::SetVisible { id, visible });
                }
                "set_enabled" => {
                    let enabled: bool = val_item.extract()?;
                    out.push(Patch::SetEnabled { id, enabled });
                }
                "set_opacity" => {
                    let opacity: f32 = val_item.extract()?;
                    let milli = (opacity.clamp(0.0, 1.0) * 1000.0).round() as u16;
                    out.push(Patch::SetOpacity { id, opacity_milli: milli });
                }
                _ => {}
            }
        }
        if !out.is_empty() {
            let _ = self.tx.send(out);
            if let Some(cb) = &self.wake {
                cb();
            }
        }
        Ok(())
    }
}

/// Live runtime session owning a compiled screen and a dedicated embedded Python thread.
pub struct LiveAppSession {
    /// Compiled UI blueprint shared with the host renderer.
    pub compiled: CompiledScreen,
    initial_tree: SceneTree,
    cmd_tx: Sender<BridgeCmd>,
    patch_rx: Receiver<Vec<Patch>>,
    join: Option<JoinHandle<()>>,
}

impl LiveAppSession {
    /// Compiles `project_dir/screens/<screen_name>.adon`, starts embedded Python, and mounts `ScreenHost`.
    pub fn start(project_dir: &Path, screen_name: &str, wake: Option<WakeCallback>) -> Result<Self, BridgeError> {
        let abs_project = project_dir.canonicalize().unwrap_or_else(|_| project_dir.to_path_buf());
        let compiled = compile_project_screen(&abs_project, screen_name).map_err(|diags| {
            let msg = diags.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n");
            BridgeError::Compile(msg)
        })?;
        let initial_tree = build_scene_tree(&compiled);
        let blueprint_json =
            serde_json::to_string(&compiled).map_err(|e| BridgeError::Compile(format!("json encode failed: {e}")))?;

        let python_root = discover_python_root(&abs_project);
        let (cmd_tx, cmd_rx) = unbounded::<BridgeCmd>();
        let (patch_tx, patch_rx) = unbounded::<Vec<Patch>>();
        let (ready_tx, ready_rx) = unbounded::<Result<(), String>>();

        let screen_owned = screen_name.to_owned();
        let proj_owned = abs_project.clone();

        let join = thread::Builder::new()
            .name("adon-py-bridge".to_owned())
            .spawn(move || {
                python_bridge_loop(
                    proj_owned,
                    python_root,
                    screen_owned,
                    blueprint_json,
                    patch_tx,
                    wake,
                    cmd_rx,
                    ready_tx,
                );
            })
            .map_err(|e| BridgeError::Python(format!("failed to spawn python bridge thread: {e}")))?;

        match ready_rx.recv_timeout(Duration::from_secs(10)) {
            Ok(Ok(())) => Ok(Self { compiled, initial_tree, cmd_tx, patch_rx, join: Some(join) }),
            Ok(Err(err)) => {
                let _ = join.join();
                Err(BridgeError::Python(err))
            }
            Err(_) => {
                let _ = cmd_tx.send(BridgeCmd::Shutdown);
                let _ = join.join();
                Err(BridgeError::Python("timed out initializing Python ScreenHost".to_owned()))
            }
        }
    }

    /// Returns a clone of the initial compiled [`SceneTree`].
    #[must_use]
    pub fn initial_scene(&self) -> SceneTree {
        self.initial_tree.clone()
    }

    /// Sends a [`UiEvent`] to Python without blocking the caller or render thread.
    pub fn send_event(&self, event: UiEvent) {
        let _ = self.cmd_tx.send(BridgeCmd::Ui(event));
    }

    /// Non-blocking drain + coalesce of all queued patches from Python.
    #[must_use]
    pub fn drain_patches(&self) -> Vec<Patch> {
        let mut batch = PatchBatch::new();
        while let Ok(chunk) = self.patch_rx.try_recv() {
            for patch in chunk {
                batch.push(patch);
            }
        }
        batch.drain_coalesced()
    }

    /// Waits up to `timeout` for at least one patch batch, then drains and coalesces any extras.
    #[must_use]
    pub fn wait_for_patches(&self, timeout: Duration) -> Vec<Patch> {
        let mut batch = PatchBatch::new();
        if let Ok(first) = self.patch_rx.recv_timeout(timeout) {
            for patch in first {
                batch.push(patch);
            }
            while let Ok(more) = self.patch_rx.try_recv() {
                for patch in more {
                    batch.push(patch);
                }
            }
        }
        batch.drain_coalesced()
    }

    /// Applies any queued patches into `tree` and returns the number of coalesced patches applied.
    pub fn apply_pending_patches(&self, tree: &mut SceneTree) -> usize {
        let patches = self.drain_patches();
        apply_patches_to_tree(patches, tree)
    }

    /// Cleanly shuts down the Python bridge thread (idempotent).
    pub fn shutdown(&mut self) {
        if let Some(handle) = self.join.take() {
            let _ = self.cmd_tx.send(BridgeCmd::Shutdown);
            let _ = handle.join();
        }
    }
}

impl Drop for LiveAppSession {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Applies coalesced patches directly to a [`SceneTree`].
pub fn apply_patches_to_tree(patches: Vec<Patch>, tree: &mut SceneTree) -> usize {
    let count = patches.len();
    for patch in patches {
        match patch {
            Patch::SetText { id, text } => {
                tree.set_text(id, text);
            }
            Patch::SetVisible { id, visible } => {
                tree.set_visible(id, visible);
            }
            Patch::SetEnabled { id, enabled } => {
                tree.set_enabled(id, enabled);
            }
            Patch::SetOpacity { id, opacity_milli } => {
                tree.set_opacity(id, f32::from(opacity_milli) / 1000.0);
            }
            Patch::Navigate { .. } => {}
        }
    }
    count
}

#[allow(clippy::too_many_arguments)]
fn python_bridge_loop(
    project_dir: PathBuf,
    python_root: Option<PathBuf>,
    screen_name: String,
    blueprint_json: String,
    patch_tx: Sender<Vec<Patch>>,
    wake: Option<WakeCallback>,
    cmd_rx: Receiver<BridgeCmd>,
    ready_tx: Sender<Result<(), String>>,
) {
    Python::with_gil(|py| {
        let host = match init_screen_host(
            py,
            &project_dir,
            python_root.as_deref(),
            &screen_name,
            &blueprint_json,
            patch_tx,
            wake,
        ) {
            Ok(h) => {
                let _ = ready_tx.send(Ok(()));
                h
            }
            Err(err) => {
                let _ = ready_tx.send(Err(err.to_string()));
                return;
            }
        };

        loop {
            // CRITICAL: release the GIL while idle so Python AppLoop / background threads run freely!
            let cmd = py.allow_threads(|| cmd_rx.recv());
            match cmd {
                Ok(BridgeCmd::Ui(UiEvent::Tap { id })) => {
                    let _ = host.call_method1(py, "dispatch_event", ("tap", id.0, ""));
                }
                Ok(BridgeCmd::Ui(UiEvent::Input { id, value })) => {
                    let _ = host.call_method1(py, "dispatch_event", ("input", id.0, value));
                }
                Ok(BridgeCmd::Ui(UiEvent::Back)) => {
                    let _ = host.call_method1(py, "dispatch_event", ("back", 0u64, ""));
                }
                Ok(BridgeCmd::Shutdown) | Err(_) => {
                    let _ = host.call_method0(py, "close");
                    break;
                }
            }
        }
    });
}

fn init_screen_host<'py>(
    py: Python<'py>,
    project_dir: &Path,
    python_root: Option<&Path>,
    screen_name: &str,
    blueprint_json: &str,
    patch_tx: Sender<Vec<Patch>>,
    wake: Option<WakeCallback>,
) -> PyResult<PyObject> {
    let sys = PyModule::import(py, "sys")?;
    let sys_path = sys.getattr("path")?.downcast_into::<PyList>()?;

    if let Some(root) = python_root {
        let root_str = root.to_string_lossy().into_owned();
        if !sys_path.contains(&root_str)? {
            sys_path.insert(0, root_str)?;
        }
    }
    let proj_str = project_dir.to_string_lossy().into_owned();
    if !sys_path.contains(&proj_str)? {
        sys_path.insert(0, &proj_str)?;
    }

    let runtime_mod = PyModule::import(py, "adon.runtime")?;
    let screen_cls = runtime_mod.call_method1("load_screen_class", (proj_str, screen_name))?;
    let sink = Py::new(py, PyPatchSink { tx: patch_tx, wake })?;
    let host = runtime_mod.getattr("ScreenHost")?.call1((screen_cls, blueprint_json, sink))?;
    Ok(host.unbind())
}

fn discover_python_root(project_dir: &Path) -> Option<PathBuf> {
    if let Some(env_path) = std::env::var_os("ADON_PYTHON_PATH") {
        let p = PathBuf::from(env_path);
        if p.join("adon/__init__.py").is_file() {
            return Some(p);
        }
    }

    let mut roots: Vec<PathBuf> = vec![project_dir.to_path_buf(), PathBuf::from(env!("CARGO_MANIFEST_DIR"))];
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.to_path_buf());
        }
    }

    for start in roots {
        for anc in start.ancestors() {
            let candidate = anc.join("python");
            if candidate.join("adon/__init__.py").is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn live_examples_counter_round_trip_via_embedded_python() {
        let counter_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter");
        let mut session = LiveAppSession::start(&counter_dir, "index", None).expect("start live counter session");

        let mut tree = session.initial_scene();
        let label_id = tree.node_by_widget_id("count_label").expect("count_label node");
        let btn_id = tree.node_by_widget_id("inc_btn").expect("inc_btn node");

        let init_patches = session.wait_for_patches(Duration::from_secs(2));
        apply_patches_to_tree(init_patches, &mut tree);
        assert_eq!(tree.nodes[&label_id].text, "Count: 0");

        let t0 = Instant::now();
        session.send_event(UiEvent::Tap { id: btn_id });
        let tap1 = session.wait_for_patches(Duration::from_secs(2));
        let tap1_elapsed = t0.elapsed();
        apply_patches_to_tree(tap1, &mut tree);
        assert_eq!(tree.nodes[&label_id].text, "Count: 1");

        let t1 = Instant::now();
        session.send_event(UiEvent::Tap { id: btn_id });
        let tap2 = session.wait_for_patches(Duration::from_secs(2));
        let tap2_elapsed = t1.elapsed();
        apply_patches_to_tree(tap2, &mut tree);
        assert_eq!(tree.nodes[&label_id].text, "Count: 2");

        eprintln!("counter round-trip latency: tap1={tap1_elapsed:?}, tap2={tap2_elapsed:?}");
        assert!(tap2_elapsed < Duration::from_millis(250));
        session.shutdown();
    }
}
