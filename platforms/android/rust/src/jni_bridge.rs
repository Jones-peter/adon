//! Android JNI entrypoint binding Kotlin `SurfaceView`, `Choreographer`,
//! `MotionEvent`, and `WindowInsets` directly into `wgpu` + `Vello` and [`AndroidEngineHost`].

use crate::host::{AndroidEngineHost, SafeAreaInsets, TouchAction};
use adon_engine::gpu::{request_adapter, request_device, wgpu, WgpuVelloBackend};
use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jdouble, jfloat, jint, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use ndk::native_window::NativeWindow;
use raw_window_handle::{AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::ptr::NonNull;
use std::sync::{Arc, Once};

static LOGGER_INIT: Once = Once::new();
static FIRST_FRAME_LOG: Once = Once::new();

fn init_logger() {
    LOGGER_INIT.call_once(|| {
        android_logger::init_once(
            android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("adon-engine"),
        );
        std::panic::set_hook(Box::new(|info| {
            let loc = info.location().map_or_else(|| "unknown".to_owned(), |l| format!("{}:{}", l.file(), l.line()));
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                *s
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.as_str()
            } else {
                "non-string panic payload"
            };
            log::error!("adon Rust panic at {loc}: {msg}");
        }));
    });
}

fn create_android_instance() -> wgpu::Instance {
    // Restrict Android to Vulkan so `wgpu_hal::gles` does not probe the same `ANativeWindow`
    // and trigger `BufferQueueProducer: connect: already connected` / `BadAlloc`.
    // Enable `ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER` so Android Emulator Vulkan drivers
    // (`vulkan.ranchu.so`, where conformance_version.major == 0) are not hidden.
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        display: None,
        backends: wgpu::Backends::from_env().unwrap_or(wgpu::Backends::VULKAN),
        flags: wgpu::InstanceFlags::from_build_config().with_env()
            | wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER,
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        backend_options: wgpu::BackendOptions::from_env_or_default(),
    })
}

fn to_jstring(env: &mut JNIEnv, msg: &str) -> jstring {
    env.new_string(msg).map(JString::into_raw).unwrap_or(std::ptr::null_mut())
}

// Field declaration order preserves safe teardown: GPU resources & swapchain surface drop before
// `backend` (device/queue), and `_window` (`ANativeWindow`) drops last.
struct AndroidSurfaceGpu {
    blitter: wgpu::util::TextureBlitter,
    target_view: wgpu::TextureView,
    target_tex: wgpu::Texture,
    surface: wgpu::Surface<'static>,
    backend: WgpuVelloBackend,
    config: wgpu::SurfaceConfiguration,
    _window: NativeWindow,
}

impl AndroidSurfaceGpu {
    fn create_vello_target(device: &wgpu::Device, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("adon-android-vello-target"),
            size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }

    fn new(instance: &wgpu::Instance, window: NativeWindow, width: u32, height: u32) -> Result<Self, String> {
        let win_ptr =
            NonNull::new(window.ptr().as_ptr().cast()).ok_or_else(|| "null ANativeWindow pointer".to_owned())?;
        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
            raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(win_ptr)),
        };
        let surface = unsafe {
            instance.create_surface_unsafe(target).map_err(|e| format!("failed to create Android wgpu surface: {e}"))?
        };
        let adapter = pollster::block_on(request_adapter(instance, Some(&surface)))?;
        let (device, queue) = pollster::block_on(request_device(&adapter))?;
        device.on_uncaptured_error(Arc::new(|err: wgpu::Error| {
            log::error!("adon wgpu uncaptured error: {err}");
        }));

        let caps = surface.get_capabilities(&adapter);
        if !caps.usages.contains(wgpu::TextureUsages::RENDER_ATTACHMENT) {
            return Err(format!("Android surface does not support RENDER_ATTACHMENT (usages: {:?})", caps.usages));
        }
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb() && matches!(f, wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm))
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| "Android surface reported no formats".to_owned())?;
        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Fifo) {
            wgpu::PresentMode::Fifo
        } else {
            wgpu::PresentMode::AutoVsync
        };
        let alpha_mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
            wgpu::CompositeAlphaMode::Opaque
        } else {
            caps.alpha_modes.first().copied().unwrap_or(wgpu::CompositeAlphaMode::Auto)
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode,
            color_space: wgpu::SurfaceColorSpace::Auto,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        let (target_tex, target_view) = Self::create_vello_target(&device, config.width, config.height);
        let blitter = wgpu::util::TextureBlitter::new(&device, format);
        let backend = WgpuVelloBackend::new_with_device(adapter, device, queue)?;
        let (gpu_name, gpu_backend) = backend.adapter_info();
        log::info!(
            "adon Android GPU initialized: {gpu_name} ({gpu_backend}) {}x{} format={format:?} present={present_mode:?} alpha={alpha_mode:?}",
            config.width,
            config.height
        );

        Ok(Self { blitter, target_view, target_tex, surface, backend, config, _window: window })
    }

    fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.config.width == w && self.config.height == h {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(self.backend.device(), &self.config);
        let (tex, view) = Self::create_vello_target(self.backend.device(), w, h);
        self.target_tex = tex;
        self.target_view = view;
    }

    fn render(&mut self, host: &mut AndroidEngineHost, dt_sec: f32) -> Result<bool, String> {
        let base_color = host.base_color();
        let scale = f64::from(self.config.width as f32 / host.logical_size().0.max(1.0));
        let keep_animating = host.step_frame(dt_sec)?;
        let _ = self.backend.encode_scene(&host.tree, host.layout_cache.rects(), &mut host.text_engine, scale.max(0.5));
        self.backend.render_to_texture_view(&self.target_view, self.config.width, self.config.height, base_color)?;

        let (frame, reconfigure_after) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) => (f, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(f) => (f, true),
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(self.backend.device(), &self.config);
                return Ok(true);
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(keep_animating);
            }
            other => {
                log::warn!("Android surface acquire skipped: {other:?}");
                return Ok(false);
            }
        };

        let surface_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .backend
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("adon-android-blit") });
        self.blitter.copy(self.backend.device(), &mut encoder, &self.target_view, &surface_view);
        self.backend.queue().submit(Some(encoder.finish()));
        self.backend.queue().present(frame);
        if reconfigure_after {
            self.surface.configure(self.backend.device(), &self.config);
        }
        FIRST_FRAME_LOG.call_once(|| {
            log::info!("adon Android first frame presented: {}x{}", self.config.width, self.config.height);
        });
        Ok(keep_animating)
    }
}

// `surface_gpu` drops before `instance` and `host`.
struct AndroidGpuRuntime {
    surface_gpu: Option<AndroidSurfaceGpu>,
    instance: wgpu::Instance,
    host: AndroidEngineHost,
}

impl AndroidGpuRuntime {
    fn from_handle<'a>(handle: jlong) -> Option<&'a mut Self> {
        (handle != 0).then(|| unsafe { &mut *(handle as *mut Self) })
    }
}

/// Creates and initializes an [`AndroidGpuRuntime`] handle for the Android host activity.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeCreate(
    mut env: JNIEnv,
    _class: JClass,
    assets_dir: JString,
    screen_name: JString,
) -> jlong {
    init_logger();
    let dir: String = env.get_string(&assets_dir).map(Into::into).unwrap_or_default();
    let screen: String = env.get_string(&screen_name).map(Into::into).unwrap_or_else(|_| "index".to_owned());
    match catch_unwind(AssertUnwindSafe(|| {
        let base = PathBuf::from(&dir);

        #[cfg(feature = "python")]
        let host_res = if base.join("screens").join(format!("{screen}.py")).is_file() {
            AndroidEngineHost::start_live(&base, &screen, None)
        } else {
            fs::read_to_string(base.join("app_bundle.json"))
                .map_err(|e| format!("failed to read app_bundle.json: {e}"))
                .and_then(|json| AndroidEngineHost::from_bundle_json(&json))
        };

        #[cfg(not(feature = "python"))]
        let host_res = {
            let _ = &screen;
            fs::read_to_string(base.join("app_bundle.json"))
                .map_err(|e| format!("failed to read app_bundle.json: {e}"))
                .and_then(|json| AndroidEngineHost::from_bundle_json(&json))
        };

        match host_res {
            Ok(host) => {
                log::info!("adon nativeCreate ready for screen '{screen}'");
                let rt = Box::new(AndroidGpuRuntime { surface_gpu: None, instance: create_android_instance(), host });
                Box::into_raw(rt) as jlong
            }
            Err(err) => {
                log::error!("adon nativeCreate failed: {err}");
                0
            }
        }
    })) {
        Ok(ptr) => ptr,
        Err(_) => {
            log::error!("adon nativeCreate panicked in Rust");
            0
        }
    }
}

/// Destroys a previously created [`AndroidGpuRuntime`] handle.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeDestroy(_env: JNIEnv, _class: JClass, handle: jlong) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if handle != 0 {
            unsafe {
                drop(Box::from_raw(handle as *mut AndroidGpuRuntime));
            }
        }
    }));
}

/// Attaches a newly created Android `Surface` (`ANativeWindow`) and initializes Vulkan/`wgpu`.
/// Returns `null` on success, or an error string describing why GPU initialization failed.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnSurfaceCreated(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    surface_obj: JObject,
    width: jint,
    height: jint,
    density: jfloat,
) -> jstring {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let Some(rt) = AndroidGpuRuntime::from_handle(handle) else {
            return Err("invalid native runtime handle".to_owned());
        };
        let w = width.max(1) as u32;
        let h = height.max(1) as u32;
        rt.surface_gpu = None;
        rt.host.on_surface_created(w, h, density);

        let win_opt = unsafe { NativeWindow::from_surface(env.get_native_interface(), surface_obj.as_raw()) };
        if let Some(window) = win_opt {
            match AndroidSurfaceGpu::new(&rt.instance, window, w, h) {
                Ok(gpu) => {
                    rt.surface_gpu = Some(gpu);
                    Ok(())
                }
                Err(err) => Err(format!("AndroidSurfaceGpu init failed: {err}")),
            }
        } else {
            Err("NativeWindow::from_surface returned null".to_owned())
        }
    }));

    match res {
        Ok(Ok(())) => std::ptr::null_mut(),
        Ok(Err(msg)) => {
            log::error!("{msg}");
            to_jstring(&mut env, &msg)
        }
        Err(_) => {
            let msg = "adon nativeOnSurfaceCreated panicked in Rust";
            log::error!("{msg}");
            to_jstring(&mut env, msg)
        }
    }
}

/// Resizes the active Android swapchain and updates display density.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnSurfaceChanged(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    width: jint,
    height: jint,
    density: jfloat,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(rt) = AndroidGpuRuntime::from_handle(handle) else {
            return;
        };
        let w = width.max(1) as u32;
        let h = height.max(1) as u32;
        rt.host.on_surface_resized(w, h, density);
        if let Some(gpu) = rt.surface_gpu.as_mut() {
            gpu.resize(w, h);
        }
    }));
}

/// Detaches the Android `Surface` while keeping the retained scene and runtime state alive.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnSurfaceDestroyed(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(rt) = AndroidGpuRuntime::from_handle(handle) {
            rt.surface_gpu = None;
            rt.host.on_surface_destroyed();
        }
    }));
}

/// Dispatches Android `MotionEvent` touch coordinates to the gesture recognizer.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnTouch(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    action: jint,
    pointer_id: jint,
    x: jfloat,
    y: jfloat,
    time_sec: jdouble,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(rt) = AndroidGpuRuntime::from_handle(handle) else {
            return;
        };
        let act = match action {
            0 => TouchAction::Down,
            1 => TouchAction::Up,
            2 => TouchAction::Move,
            _ => TouchAction::Cancel,
        };
        let _ = rt.host.on_touch(act, pointer_id, x, y, time_sec);
    }));
}

/// Updates system bar, cutout, and IME keyboard safe-area insets in dp.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnInsetsChanged(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    top: jfloat,
    right: jfloat,
    bottom: jfloat,
    left: jfloat,
    ime_bottom: jfloat,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(rt) = AndroidGpuRuntime::from_handle(handle) {
            rt.host.on_insets_changed(SafeAreaInsets { top, right, bottom, left, ime_bottom });
        }
    }));
}

/// Forwards Android system back button/gesture events to the runtime.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnBackPressed(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jboolean {
    match catch_unwind(AssertUnwindSafe(|| {
        AndroidGpuRuntime::from_handle(handle).is_some_and(|rt| rt.host.on_back_pressed())
    })) {
        Ok(true) => JNI_TRUE,
        Ok(false) => JNI_FALSE,
        Err(_) => {
            log::error!("adon nativeOnBackPressed panicked in Rust");
            JNI_FALSE
        }
    }
}

/// Notifies the host runtime that the Android activity paused.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnPause(_env: JNIEnv, _class: JClass, handle: jlong) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(rt) = AndroidGpuRuntime::from_handle(handle) {
            rt.host.on_pause();
        }
    }));
}

/// Notifies the host runtime that the Android activity resumed.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeOnResume(_env: JNIEnv, _class: JClass, handle: jlong) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(rt) = AndroidGpuRuntime::from_handle(handle) {
            rt.host.on_resume();
        }
    }));
}

/// Advances frame animations and renders one frame to the attached Android surface.
#[no_mangle]
pub extern "system" fn Java_dev_adon_host_AdonNative_nativeRenderFrame(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    dt_sec: jfloat,
) -> jboolean {
    match catch_unwind(AssertUnwindSafe(|| {
        let Some(rt) = AndroidGpuRuntime::from_handle(handle) else {
            return JNI_FALSE;
        };
        let Some(gpu) = rt.surface_gpu.as_mut() else {
            return JNI_FALSE;
        };
        match gpu.render(&mut rt.host, dt_sec) {
            Ok(true) => JNI_TRUE,
            Ok(false) => JNI_FALSE,
            Err(err) => {
                log::error!("Android render error: {err}");
                JNI_FALSE
            }
        }
    })) {
        Ok(v) => v,
        Err(_) => {
            log::error!("adon nativeRenderFrame panicked in Rust");
            JNI_FALSE
        }
    }
}
