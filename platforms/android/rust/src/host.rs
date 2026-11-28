//! Platform-neutral Android lifecycle, touch/fling gesture recognizer, safe-area
//! + IME inset layout controller, and GPU frame driver.

#![forbid(unsafe_code)]

use adon_compiler::CompiledScreen;
use adon_engine::gpu::{ViewportParams, WgpuVelloBackend};
use adon_engine::{Animator, Background, Color, LayoutCache, LayoutRect, NodeId, SceneTree, TextEngine};
use adon_runtime::build_scene_tree;
use adon_runtime::UiEvent;
#[cfg(feature = "python")]
use adon_runtime::{apply_patches_to_tree, LiveAppSession, WakeCallback};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
#[cfg(feature = "python")]
use std::path::Path;
#[cfg(feature = "python")]
use std::time::Duration;

/// Slop threshold in logical dp distinguishing a tap from a vertical scroll drag.
pub const TAP_SLOP_DP: f32 = 8.0;
const FLING_FRICTION: f32 = 6.5;
const MIN_FLING_VELOCITY: f32 = 20.0;

/// Serialized app bundle packaged into Android `assets/adon/app_bundle.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AndroidAppBundle {
    /// Bundle schema version.
    pub protocol_version: u32,
    /// Human-readable application name from `adon.toml`.
    pub app_name: String,
    /// Reverse-DNS application identifier (e.g. `dev.adon.examples.counter`).
    pub app_id: String,
    /// Semantic version string.
    pub version: String,
    /// Initial screen key inside `screens`.
    pub entry: String,
    /// Compiled screens keyed by screen name (e.g. `"index"`).
    pub screens: BTreeMap<String, CompiledScreen>,
}

/// Safe-area and soft-keyboard (IME) insets in logical dp.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SafeAreaInsets {
    /// Status bar / display cutout top inset in dp.
    pub top: f32,
    /// Right display cutout / navigation bar inset in dp.
    pub right: f32,
    /// Bottom system navigation bar inset in dp.
    pub bottom: f32,
    /// Left display cutout / navigation bar inset in dp.
    pub left: f32,
    /// Soft keyboard (IME) bottom overlap in dp.
    pub ime_bottom: f32,
}

/// Android touch event kind (`MotionEvent` actions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    /// Finger touched the screen (`ACTION_DOWN`).
    Down,
    /// Finger moved across the screen (`ACTION_MOVE`).
    Move,
    /// Finger lifted from the screen (`ACTION_UP`).
    Up,
    /// Gesture interrupted by parent or system (`ACTION_CANCEL`).
    Cancel,
}

/// High-level action produced by [`AndroidEngineHost`] after handling input/lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidHostAction {
    /// Nothing changed that requires redraw or Python dispatch.
    None,
    /// Visual state changed (hover/press/scroll); schedule next frame.
    RequestRedraw,
    /// Gesture completed as a widget tap/input event and was dispatched to Python.
    DispatchEvent(UiEvent),
    /// Back button was not handled by Python so OS default back behavior should run.
    BackUnhandled,
}

/// Tracks pointer tap vs vertical drag gesture disambiguation.
#[derive(Debug, Clone, Default)]
pub struct TouchGestureState {
    active_pointer: Option<i32>,
    down_x: f32,
    down_y: f32,
    last_y: f32,
    last_time_sec: f64,
    dragging: bool,
    pressed_node: Option<NodeId>,
    scroll_target: Option<NodeId>,
}

/// Smooth exponential inertial scroll momentum controller.
#[derive(Debug, Clone, Default)]
pub struct ScrollMomentum {
    /// Vertical scroll velocity in dp/sec.
    pub velocity_y: f32,
    /// Current target scrollable node ID.
    pub target_node: Option<NodeId>,
}

impl ScrollMomentum {
    /// Advances scroll momentum by `dt_sec` seconds and updates the target `ScrollView`.
    pub fn tick(&mut self, tree: &mut SceneTree, dt_sec: f32) -> bool {
        let Some(node_id) = self.target_node else {
            return false;
        };
        if self.velocity_y.abs() < MIN_FLING_VELOCITY {
            self.velocity_y = 0.0;
            return false;
        }
        let dt = dt_sec.clamp(0.0, 0.05);
        let current = tree.nodes.get(&node_id).map(|n| n.scroll_offset_y).unwrap_or(0.0);
        let next = (current + self.velocity_y * dt).max(0.0);
        tree.set_scroll_y(node_id, next);
        if next == 0.0 && self.velocity_y < 0.0 {
            self.velocity_y = 0.0;
            return false;
        }
        self.velocity_y *= (-FLING_FRICTION * dt).exp();
        self.velocity_y.abs() >= MIN_FLING_VELOCITY
    }
}

/// Platform-neutral Android runtime host owning the retained scene, layout cache,
/// animator, touch/fling state, and optional live `PyO3` session.
pub struct AndroidEngineHost {
    /// Retained scene tree.
    pub tree: SceneTree,
    /// Complex-script text shaping engine (`Parley`).
    pub text_engine: TextEngine,
    /// Incremental `taffy` layout cache.
    pub layout_cache: LayoutCache,
    /// Spring & continuous animation clock.
    pub animator: Animator,
    /// Current logical safe-area + IME insets.
    pub insets: SafeAreaInsets,
    /// Current touch recognizer state.
    pub gesture: TouchGestureState,
    /// Inertial scroll state.
    pub momentum: ScrollMomentum,
    viewport_w: u32,
    viewport_h: u32,
    density: f32,
    base_root_padding: f32,
    paused: bool,
    surface_ready: bool,
    #[cfg(feature = "python")]
    session: Option<LiveAppSession>,
}

impl AndroidEngineHost {
    /// Creates an [`AndroidEngineHost`] from an already-compiled [`CompiledScreen`].
    #[must_use]
    pub fn from_compiled_screen(screen: &CompiledScreen) -> Self {
        let tree = build_scene_tree(screen);
        let base_root_padding = tree.root.and_then(|id| tree.nodes.get(&id)).map(|n| n.style.padding).unwrap_or(0.0);
        Self {
            tree,
            text_engine: TextEngine::new(),
            layout_cache: LayoutCache::new(),
            animator: Animator::new(),
            insets: SafeAreaInsets::default(),
            gesture: TouchGestureState::default(),
            momentum: ScrollMomentum::default(),
            viewport_w: 1080,
            viewport_h: 2400,
            density: 3.0,
            base_root_padding,
            paused: false,
            surface_ready: false,
            #[cfg(feature = "python")]
            session: None,
        }
    }

    /// Parses either an [`AndroidAppBundle`] or single [`CompiledScreen`] JSON payload.
    pub fn from_bundle_json(json_str: &str) -> Result<Self, String> {
        if let Ok(bundle) = serde_json::from_str::<AndroidAppBundle>(json_str) {
            let screen = bundle
                .screens
                .get(&bundle.entry)
                .or_else(|| bundle.screens.values().next())
                .ok_or_else(|| "AndroidAppBundle contains zero screens".to_owned())?;
            return Ok(Self::from_compiled_screen(screen));
        }
        let screen: CompiledScreen =
            serde_json::from_str(json_str).map_err(|e| format!("invalid Android bundle JSON: {e}"))?;
        Ok(Self::from_compiled_screen(&screen))
    }

    /// Compiles `project_dir/screens/<screen_name>.adon` and starts a live embedded Python session.
    #[cfg(feature = "python")]
    pub fn start_live(project_dir: &Path, screen_name: &str, wake: Option<WakeCallback>) -> Result<Self, String> {
        let session = LiveAppSession::start(project_dir, screen_name, wake).map_err(|e| e.to_string())?;
        let mut tree = session.initial_scene();
        let init = session.wait_for_patches(Duration::from_secs(2));
        apply_patches_to_tree(init, &mut tree);
        let base_root_padding = tree.root.and_then(|id| tree.nodes.get(&id)).map(|n| n.style.padding).unwrap_or(0.0);

        Ok(Self {
            tree,
            text_engine: TextEngine::new(),
            layout_cache: LayoutCache::new(),
            animator: Animator::new(),
            insets: SafeAreaInsets::default(),
            gesture: TouchGestureState::default(),
            momentum: ScrollMomentum::default(),
            viewport_w: 1080,
            viewport_h: 2400,
            density: 3.0,
            base_root_padding,
            paused: false,
            surface_ready: false,
            session: Some(session),
        })
    }

    /// Returns logical `(width, height)` derived from physical pixels and display density.
    #[must_use]
    pub fn logical_size(&self) -> (f32, f32) {
        let d = self.density.max(0.5);
        let lw = (self.viewport_w.max(1) as f32) / d;
        let raw_lh = (self.viewport_h.max(1) as f32) / d;
        let bottom_reserve = self.insets.bottom.max(self.insets.ime_bottom);
        let lh = (raw_lh - bottom_reserve).max(1.0);
        (lw, lh)
    }

    /// Returns whether an active Android `Surface` is currently attached.
    #[must_use]
    pub const fn is_surface_ready(&self) -> bool {
        self.surface_ready
    }

    /// Returns whether Android lifecycle is currently paused.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    /// Handles `SurfaceHolder.Callback.surfaceCreated`.
    pub fn on_surface_created(&mut self, width_px: u32, height_px: u32, density: f32) {
        self.viewport_w = width_px.max(1);
        self.viewport_h = height_px.max(1);
        self.density = density.max(0.5);
        self.surface_ready = true;
        self.sync_root_viewport();
    }

    /// Handles `SurfaceHolder.Callback.surfaceChanged`.
    pub fn on_surface_resized(&mut self, width_px: u32, height_px: u32, density: f32) {
        self.viewport_w = width_px.max(1);
        self.viewport_h = height_px.max(1);
        self.density = density.max(0.5);
        self.sync_root_viewport();
    }

    /// Handles `SurfaceHolder.Callback.surfaceDestroyed`, preserving scene + Python state.
    pub fn on_surface_destroyed(&mut self) {
        self.surface_ready = false;
        if let Some(pressed) = self.gesture.pressed_node.take() {
            self.tree.set_pressed(pressed, false);
        }
        self.gesture.active_pointer = None;
    }

    /// Handles `Activity.onPause`.
    pub fn on_pause(&mut self) {
        self.paused = true;
        self.momentum.velocity_y = 0.0;
    }

    /// Handles `Activity.onResume`.
    pub fn on_resume(&mut self) {
        self.paused = false;
        self.tree.dirty = true;
    }

    /// Updates safe-area and IME keyboard insets (dp).
    pub fn on_insets_changed(&mut self, insets: SafeAreaInsets) {
        self.insets = insets;
        self.sync_root_viewport();
    }

    /// Handles Android `MotionEvent` touch input, disambiguating taps vs vertical scroll flings.
    pub fn on_touch(
        &mut self,
        action: TouchAction,
        pointer_id: i32,
        x_px: f32,
        y_px: f32,
        time_sec: f64,
    ) -> AndroidHostAction {
        let d = self.density.max(0.5);
        let x = x_px / d;
        let y = y_px / d;

        match action {
            TouchAction::Down => {
                self.momentum.velocity_y = 0.0;
                self.gesture.active_pointer = Some(pointer_id);
                self.gesture.down_x = x;
                self.gesture.down_y = y;
                self.gesture.last_y = y;
                self.gesture.last_time_sec = time_sec;
                self.gesture.dragging = false;
                self.gesture.scroll_target = self.find_scroll_container();

                if self.ensure_layout().is_ok() {
                    let hit = self.tree.hit_test(self.layout_cache.rects(), x, y);
                    self.gesture.pressed_node = hit;
                    if let Some(id) = hit {
                        self.tree.set_pressed(id, true);
                        return AndroidHostAction::RequestRedraw;
                    }
                }
                AndroidHostAction::None
            }
            TouchAction::Move => {
                if self.gesture.active_pointer != Some(pointer_id) {
                    return AndroidHostAction::None;
                }
                let dx = x - self.gesture.down_x;
                let dy_total = y - self.gesture.down_y;
                if !self.gesture.dragging && (dx * dx + dy_total * dy_total).sqrt() > TAP_SLOP_DP {
                    self.gesture.dragging = true;
                    if let Some(pressed) = self.gesture.pressed_node.take() {
                        self.tree.set_pressed(pressed, false);
                    }
                }
                if self.gesture.dragging {
                    let dy = y - self.gesture.last_y;
                    let dt = (time_sec - self.gesture.last_time_sec).max(0.001) as f32;
                    self.gesture.last_y = y;
                    self.gesture.last_time_sec = time_sec;
                    if let Some(scroll_id) = self.gesture.scroll_target {
                        let current = self.tree.nodes.get(&scroll_id).map(|n| n.scroll_offset_y).unwrap_or(0.0);
                        self.tree.set_scroll_y(scroll_id, (current - dy).max(0.0));
                        self.momentum.target_node = Some(scroll_id);
                        self.momentum.velocity_y = (-dy / dt).clamp(-4500.0, 4500.0);
                        return AndroidHostAction::RequestRedraw;
                    }
                }
                AndroidHostAction::None
            }
            TouchAction::Up => {
                if self.gesture.active_pointer != Some(pointer_id) {
                    return AndroidHostAction::None;
                }
                self.gesture.active_pointer = None;
                let was_dragging = self.gesture.dragging;
                self.gesture.dragging = false;

                if let Some(pressed) = self.gesture.pressed_node.take() {
                    self.tree.set_pressed(pressed, false);
                    if !was_dragging {
                        let still_inside = self.ensure_layout().is_ok()
                            && self.tree.hit_test(self.layout_cache.rects(), x, y) == Some(pressed);
                        if still_inside {
                            let evt = UiEvent::Tap { id: pressed };
                            #[cfg(feature = "python")]
                            if let Some(sess) = &self.session {
                                sess.send_event(evt.clone());
                            }
                            return AndroidHostAction::DispatchEvent(evt);
                        }
                    }
                    return AndroidHostAction::RequestRedraw;
                }
                if was_dragging && self.momentum.velocity_y.abs() >= MIN_FLING_VELOCITY {
                    AndroidHostAction::RequestRedraw
                } else {
                    AndroidHostAction::None
                }
            }
            TouchAction::Cancel => {
                self.gesture.active_pointer = None;
                self.gesture.dragging = false;
                if let Some(pressed) = self.gesture.pressed_node.take() {
                    self.tree.set_pressed(pressed, false);
                    return AndroidHostAction::RequestRedraw;
                }
                AndroidHostAction::None
            }
        }
    }

    /// Forwards Android system back press/gesture; returns `true` if handled.
    pub fn on_back_pressed(&mut self) -> bool {
        #[cfg(feature = "python")]
        if let Some(sess) = &self.session {
            sess.send_event(UiEvent::Back);
            return true;
        }
        false
    }

    /// Drains Python patches, ticks animations & scroll momentum, updates cached layout,
    /// and returns `true` when another frame should be scheduled for active animations.
    pub fn step_frame(&mut self, dt_sec: f32) -> Result<bool, String> {
        #[cfg(feature = "python")]
        if let Some(sess) = &self.session {
            let _ = sess.apply_pending_patches(&mut self.tree);
        }

        let scroll_active = self.momentum.tick(&mut self.tree, dt_sec);
        let (opacity_updates, _) = self.animator.tick(dt_sec);
        for (id, op) in opacity_updates {
            self.tree.set_opacity(id, op);
        }
        let anim_active = self.animator.has_active_springs();

        self.sync_root_viewport();
        let (lw, lh) = self.logical_size();
        let _ = self.layout_cache.compute(&self.tree, &mut self.text_engine, lw, lh).map_err(|e| e.to_string())?;
        self.tree.dirty = false;
        self.tree.layout_dirty = false;

        Ok(scroll_active || anim_active)
    }

    /// Borrows the latest computed layout rectangles.
    #[must_use]
    pub fn rects(&self) -> &HashMap<NodeId, LayoutRect> {
        self.layout_cache.rects()
    }

    /// Returns the base clear color for the scene root.
    #[must_use]
    pub fn base_color(&self) -> Color {
        if let Some(root_id) = self.tree.root {
            if let Some(root) = self.tree.nodes.get(&root_id) {
                if let Some(Background::Solid(c)) = root.paint.background {
                    return c;
                }
            }
        }
        Color::rgb(248, 250, 252)
    }

    /// Renders the current host frame offscreen via [`WgpuVelloBackend`] into tight `RGBA8` pixels.
    pub fn render_headless_rgba(&mut self, backend: &mut WgpuVelloBackend) -> Result<Vec<u8>, String> {
        let base_color = self.base_color();
        let w = self.viewport_w.max(1);
        let h = self.viewport_h.max(1);
        let scale = f64::from(self.density.max(0.5));
        let _ = self.step_frame(1.0 / 60.0)?;
        let (rgba, _stats) = backend.render_to_rgba(
            &self.tree,
            self.layout_cache.rects(),
            &mut self.text_engine,
            ViewportParams { width: w, height: h, scale_factor: scale, base_color },
        )?;
        Ok(rgba)
    }

    fn ensure_layout(&mut self) -> Result<(), String> {
        self.sync_root_viewport();
        let (lw, lh) = self.logical_size();
        let _ = self.layout_cache.compute(&self.tree, &mut self.text_engine, lw, lh).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn find_scroll_container(&self) -> Option<NodeId> {
        self.tree.nodes.values().find(|n| n.tag == "ScrollView" || n.style.overflow_clip).map(|n| n.id)
    }

    fn sync_root_viewport(&mut self) {
        let (lw, lh) = self.logical_size();
        let inset_pad = self.base_root_padding + self.insets.top.max(self.insets.left).max(self.insets.right);
        if let Some(root_id) = self.tree.root {
            if let Some(root) = self.tree.nodes.get_mut(&root_id) {
                let size_changed = root.style.width != Some(lw) || root.style.height != Some(lh);
                let pad_changed = (root.style.padding - inset_pad).abs() > f32::EPSILON;
                if size_changed || pad_changed {
                    root.style.width = Some(lw);
                    root.style.height = Some(lh);
                    root.style.padding = inset_pad;
                    self.tree.dirty = true;
                    self.tree.layout_dirty = true;
                    self.tree.version = self.tree.version.wrapping_add(1);
                    self.tree.layout_version = self.tree.layout_version.wrapping_add(1);
                }
            }
        }
    }
}

#[cfg(feature = "python")]
impl Drop for AndroidEngineHost {
    fn drop(&mut self) {
        if let Some(mut sess) = self.session.take() {
            sess.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adon_compiler::{check_markup, compile_screen};
    use adon_engine::{BoxStyle, FlexDirection, SceneNode};

    #[test]
    fn surface_destroy_and_recreate_preserves_scene_and_state() {
        let doc = check_markup(
            "counter.adon",
            "<Screen title='Counter'><Column><Text id='lbl'>Count: 7</Text><Button id='btn' kind='primary'>Tap</Button></Column></Screen>",
        )
        .unwrap();
        let compiled = compile_screen(&doc, &[]);
        let mut host = AndroidEngineHost::from_compiled_screen(&compiled);

        host.on_surface_created(1080, 2400, 3.0);
        assert!(host.is_surface_ready());
        let lbl = host.tree.node_by_widget_id("lbl").unwrap();
        host.tree.set_text(lbl, "Count: 7");

        host.on_pause();
        host.on_surface_destroyed();
        assert!(host.is_paused());
        assert!(!host.is_surface_ready());

        // Surface recreation & resume preserves retained node state and resumes cleanly.
        host.on_surface_created(2400, 1080, 3.0);
        host.on_resume();
        assert!(host.is_surface_ready());
        assert!(!host.is_paused());
        assert_eq!(host.tree.nodes[&lbl].text, "Count: 7");
        let _ = host.step_frame(1.0 / 60.0).unwrap();
        let root_id = host.tree.root.unwrap();
        assert_eq!(host.rects()[&root_id].width, 800.0);
    }

    #[test]
    fn touch_tap_emits_tap_while_vertical_drag_cancels_tap_and_scrolls_with_momentum() {
        let mut tree = SceneTree::new();
        let mut root = SceneNode::new(NodeId(1), "ScrollView");
        root.style = BoxStyle {
            width: Some(360.0),
            height: Some(640.0),
            overflow_clip: true,
            direction: FlexDirection::Column,
            ..BoxStyle::default()
        };
        root.children = vec![NodeId(2)];

        let mut btn = SceneNode::new(NodeId(2), "Button");
        btn.interactive = true;
        btn.style = BoxStyle { width: Some(200.0), height: Some(60.0), ..BoxStyle::default() };

        tree.insert(root);
        tree.insert(btn);

        let mut host = AndroidEngineHost {
            tree,
            text_engine: TextEngine::new(),
            layout_cache: LayoutCache::new(),
            animator: Animator::new(),
            insets: SafeAreaInsets::default(),
            gesture: TouchGestureState::default(),
            momentum: ScrollMomentum::default(),
            viewport_w: 1080,
            viewport_h: 1920,
            density: 3.0,
            base_root_padding: 0.0,
            paused: false,
            surface_ready: true,
            #[cfg(feature = "python")]
            session: None,
        };

        // Case 1: Clean tap at (150px, 90px) == (50dp, 30dp) hits Button NodeId(2).
        assert_eq!(host.on_touch(TouchAction::Down, 0, 150.0, 90.0, 0.0), AndroidHostAction::RequestRedraw);
        assert_eq!(
            host.on_touch(TouchAction::Up, 0, 153.0, 92.0, 0.05),
            AndroidHostAction::DispatchEvent(UiEvent::Tap { id: NodeId(2) })
        );

        // Case 2: Swipe upward by 180px (60dp > 8dp slop) cancels tap and engages scroll + momentum.
        host.on_touch(TouchAction::Down, 0, 150.0, 90.0, 1.00);
        assert_eq!(host.on_touch(TouchAction::Move, 0, 150.0, 90.0 - 180.0, 1.05), AndroidHostAction::RequestRedraw);
        assert!(!host.tree.nodes[&NodeId(2)].pressed);
        assert!(host.tree.nodes[&NodeId(1)].scroll_offset_y >= 59.0);
        let up_res = host.on_touch(TouchAction::Up, 0, 150.0, 90.0 - 180.0, 1.06);
        assert_ne!(up_res, AndroidHostAction::DispatchEvent(UiEvent::Tap { id: NodeId(2) }));

        let before = host.tree.nodes[&NodeId(1)].scroll_offset_y;
        let still_moving = host.step_frame(1.0 / 60.0).unwrap();
        assert!(still_moving);
        assert!(host.tree.nodes[&NodeId(1)].scroll_offset_y > before);
    }

    #[test]
    fn safe_area_and_ime_insets_adjust_viewport_layout() {
        let doc = check_markup("insets.adon", "<Screen><Text id='t'>Hello</Text></Screen>").unwrap();
        let mut host = AndroidEngineHost::from_compiled_screen(&compile_screen(&doc, &[]));
        host.on_surface_created(1080, 2400, 3.0); // 360x800 dp

        host.on_insets_changed(SafeAreaInsets { top: 44.0, right: 0.0, bottom: 24.0, left: 0.0, ime_bottom: 280.0 });
        let t_id = host.tree.node_by_widget_id("t").unwrap();
        let root_id = host.tree.root.unwrap();
        let _ = host.step_frame(1.0 / 60.0).unwrap();
        assert_eq!(host.rects()[&t_id].y, 44.0);
        assert_eq!(host.rects()[&root_id].height, 800.0 - 280.0);
    }

    #[cfg(feature = "python")]
    #[test]
    fn live_android_host_runs_examples_counter_and_handles_touch_tap() {
        let counter_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/counter");
        let mut host = AndroidEngineHost::start_live(&counter_dir, "index", None).expect("start Android live counter");
        host.on_surface_created(1080, 2400, 3.0);

        let btn_id = host.tree.node_by_widget_id("inc_btn").unwrap();
        let label_id = host.tree.node_by_widget_id("count_label").unwrap();
        assert_eq!(host.tree.nodes[&label_id].text, "Count: 0");

        let btn_rect = {
            let _ = host.step_frame(1.0 / 60.0).unwrap();
            host.rects()[&btn_id]
        };
        let cx_px = (btn_rect.x + btn_rect.width * 0.5) * 3.0;
        let cy_px = (btn_rect.y + btn_rect.height * 0.5) * 3.0;

        host.on_touch(TouchAction::Down, 0, cx_px, cy_px, 0.0);
        assert_eq!(
            host.on_touch(TouchAction::Up, 0, cx_px, cy_px, 0.04),
            AndroidHostAction::DispatchEvent(UiEvent::Tap { id: btn_id })
        );

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while std::time::Instant::now() < deadline {
            let _ = host.step_frame(1.0 / 60.0).unwrap();
            if host.tree.nodes[&label_id].text == "Count: 1" {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(host.tree.nodes[&label_id].text, "Count: 1");

        // Verify surface destroy/recreate keeps Python count intact and renders offscreen Vulkan GPU frame.
        host.on_surface_destroyed();
        host.on_surface_created(1080, 2400, 3.0);
        let mut backend = match WgpuVelloBackend::new_headless() {
            Ok(b) => b,
            Err(err) if std::env::var_os("CI").is_some() => {
                eprintln!("skipping GPU render assertion on headless CI without compute GPU: {err}");
                return;
            }
            Err(err) => panic!("init GPU backend: {err}"),
        };
        let rgba = host.render_headless_rgba(&mut backend).expect("render Android headless frame");
        assert_eq!(rgba.len(), 1080 * 2400 * 4);
    }
}
