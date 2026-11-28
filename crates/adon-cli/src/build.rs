use crate::check;
use adon_compiler::{compile_project_screen, CompiledScreen};
use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

const FORBIDDEN_MOBILE_IMPORTS: &[(&str, &str)] = &[
    ("psycopg2", "direct PostgreSQL drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("psycopg", "direct PostgreSQL drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("pymysql", "direct database drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("mysql.connector", "direct database drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("pymongo", "direct database drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("cx_Oracle", "direct database drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("pyodbc", "direct database drivers are forbidden in client bundles; use a backend API via `adon.http`"),
    ("sqlalchemy", "server ORM packages are forbidden in client bundles; keep DB logic on your backend"),
    ("tkinter", "desktop `tkinter` is unavailable on Android/iOS; use `.adon` components instead"),
    ("idlelib", "desktop `idlelib` is unavailable on Android/iOS"),
    ("turtle", "desktop `turtle` is unavailable on Android/iOS"),
];

#[derive(Serialize)]
struct CompiledAppBundle {
    protocol_version: u32,
    app_name: String,
    app_id: String,
    version: String,
    entry: String,
    screens: BTreeMap<String, CompiledScreen>,
}

#[derive(Serialize)]
struct AssetManifest {
    protocol_version: u32,
    app_id: String,
    version: String,
    screen_count: usize,
    bundle_bytes: u64,
}

struct AppMetadata {
    name: String,
    app_id: String,
    version: String,
    permissions: Vec<String>,
    network_allows: Vec<String>,
}

pub fn run(args: &[String]) -> i32 {
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return 0;
    }

    let target = args[0].as_str();
    if target != "android" {
        eprintln!(
            "error: build target `{target}` is not implemented yet\n  help: Android is first in our rollout (`adon build android [path] [--stage-only]`)"
        );
        return 2;
    }

    build_android(&args[1..])
}

fn print_help() {
    println!(
        "\
USAGE:
    adon build android [path] [--apk | --aab] [--release] [--stage-only] [--out <dir>]

OPTIONS:
    --stage-only        Compile screens/bytecode and stage the customized Android Gradle project without compiling APKs
    --apk               Build APK (default when native Android toolchain is installed)
    --aab               Build Play Store Android App Bundle
    --release           Configure release build (signing via ADON_ANDROID_KEYSTORE* env vars)
    --out <dir>         Output directory for the staged Android project (default: <project>/build/android)"
    );
}

fn build_android(args: &[String]) -> i32 {
    let stage_only = args.iter().any(|a| a == "--stage-only");
    let release_mode = args.iter().any(|a| a == "--release");
    let want_aab = args.iter().any(|a| a == "--aab");

    let mut out_override: Option<PathBuf> = None;
    let mut project_arg: Option<&str> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--out" {
            let Some(next) = args.get(i + 1) else {
                eprintln!("error: `--out` requires a directory path");
                return 2;
            };
            out_override = Some(PathBuf::from(next));
            i += 2;
            continue;
        }
        if !a.starts_with('-') && project_arg.is_none() {
            project_arg = Some(a);
        }
        i += 1;
    }

    let project_str = project_arg.unwrap_or(".");
    let check_code = check::run(&[project_str.to_owned()]);
    if check_code != 0 {
        return check_code;
    }

    let project_dir =
        strip_verbatim_prefix(Path::new(project_str).canonicalize().unwrap_or_else(|_| PathBuf::from(project_str)));
    if let Err(err) = check_mobile_safety(&project_dir) {
        eprintln!("mobile bundle safety check failed:\n{err}");
        return 1;
    }

    let meta = match read_app_metadata(&project_dir) {
        Ok(m) => m,
        Err(err) => {
            eprintln!("error reading adon.toml: {err}");
            return 1;
        }
    };

    let compiled_screens = match compile_all_screens(&project_dir) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("compile failed:\n{err}");
            return 1;
        }
    };

    let out_dir = out_override.unwrap_or_else(|| project_dir.join("build").join("android"));
    if let Err(err) = stage_android_project(&project_dir, &out_dir, &meta, &compiled_screens, release_mode) {
        eprintln!("failed to stage Android project: {err}");
        return 1;
    }

    println!("staged Android project at {}", out_dir.to_string_lossy().replace('\\', "/"));
    println!("  app_id: {}", meta.app_id);
    println!("  screens compiled: {}", compiled_screens.len());

    if stage_only {
        return 0;
    }

    match run_native_and_gradle_build(&project_dir, &out_dir, release_mode, want_aab) {
        Ok(artifact) => {
            println!("built Android artifact: {}", artifact.to_string_lossy().replace('\\', "/"));
            0
        }
        Err(err) => {
            eprintln!("Android native/Gradle build could not complete:\n{err}");
            eprintln!(
                "  note: the staged Gradle + bytecode bundle is ready at `{}`",
                out_dir.to_string_lossy().replace('\\', "/")
            );
            eprintln!(
                "  help: run `adon doctor` and `scripts/setup-android.ps1` to configure NDK/JDK/Android SDK targets"
            );
            1
        }
    }
}

fn check_mobile_safety(project_dir: &Path) -> Result<(), String> {
    let mut violations = Vec::new();
    for entry in WalkDir::new(project_dir)
        .into_iter()
        .filter_entry(|e| {
            !matches!(e.file_name().to_str(), Some(".git" | "target" | "build" | ".venv" | "__pycache__" | "site"))
        })
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|s| s.to_str()) != Some("py") {
            continue;
        }
        let src = fs::read_to_string(path).map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
        for (line_idx, raw_line) in src.lines().enumerate() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if !(line.starts_with("import ") || line.starts_with("from ")) {
                continue;
            }
            for &(banned, reason) in FORBIDDEN_MOBILE_IMPORTS {
                if import_line_mentions(line, banned) {
                    violations.push(format!(
                        "{}:{}: forbidden mobile import `{banned}` — {reason}",
                        path.to_string_lossy().replace('\\', "/"),
                        line_idx + 1
                    ));
                }
            }
        }
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations.join("\n"))
    }
}

fn import_line_mentions(line: &str, module: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.')
        .any(|tok| tok == module || tok.starts_with(&format!("{module}.")))
}

fn read_app_metadata(project_dir: &Path) -> Result<AppMetadata, String> {
    let raw = fs::read_to_string(project_dir.join("adon.toml")).map_err(|e| e.to_string())?;
    let table: toml::Table = raw.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let app = table.get("app").and_then(toml::Value::as_table).ok_or("missing [app] section")?;

    let name = app.get("name").and_then(toml::Value::as_str).unwrap_or("adon App").to_owned();
    let app_id =
        app.get("id").and_then(toml::Value::as_str).map(str::to_owned).unwrap_or_else(|| sanitize_app_id(&name));
    let version = app.get("version").and_then(toml::Value::as_str).unwrap_or("0.1.0").to_owned();

    let mut permissions = Vec::new();
    if let Some(perms) = table.get("permissions").and_then(toml::Value::as_table) {
        for (k, v) in perms {
            if v.as_bool() == Some(true) {
                permissions.push(k.clone());
            }
        }
    }

    let network_allows = table
        .get("network")
        .and_then(toml::Value::as_table)
        .and_then(|n| n.get("allow"))
        .and_then(toml::Value::as_array)
        .map(|arr| arr.iter().filter_map(toml::Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();

    Ok(AppMetadata { name, app_id, version, permissions, network_allows })
}

fn sanitize_app_id(name: &str) -> String {
    let slug: String =
        name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("dev.adon.{}", slug.trim_matches('_'))
}

fn compile_all_screens(project_dir: &Path) -> Result<BTreeMap<String, CompiledScreen>, String> {
    let screens_dir = project_dir.join("screens");
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(&screens_dir).map_err(|e| format!("cannot read screens/: {e}"))?.filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.ends_with(".adon") || name.starts_with("_layout") {
            continue;
        }
        let stem = name.trim_end_matches(".adon");
        let compiled = compile_project_screen(project_dir, stem)
            .map_err(|diags| diags.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"))?;
        out.insert(stem.to_owned(), compiled);
    }

    if out.is_empty() {
        return Err("no `.adon` screens found under `screens/`".to_owned());
    }
    Ok(out)
}

fn stage_android_project(
    project_dir: &Path,
    out_dir: &Path,
    meta: &AppMetadata,
    screens: &BTreeMap<String, CompiledScreen>,
    release_mode: bool,
) -> Result<(), String> {
    let template_dir = discover_android_template(project_dir)
        .ok_or_else(|| "could not locate `platforms/android` Gradle shell template".to_owned())?;

    copy_dir_filtered(&template_dir, out_dir)?;

    if let Some(sdk) = discover_android_sdk() {
        let escaped = sdk.to_string_lossy().replace('\\', "/");
        let local_props = format!("sdk.dir={escaped}\n");
        let _ = fs::write(out_dir.join("local.properties"), local_props);
    }

    let app_dir = out_dir.join("app");
    let config_kts = format!(
        "extra[\"adonApplicationId\"] = {:?}\nextra[\"adonVersionName\"] = {:?}\nextra[\"adonVersionCode\"] = 1\nextra[\"adonAppName\"] = {:?}\n",
        meta.app_id, meta.version, meta.name
    );
    fs::write(app_dir.join("app_config.gradle.kts"), config_kts).map_err(|e| e.to_string())?;

    let manifest_xml = generate_manifest_xml(meta, release_mode);
    let main_dir = app_dir.join("src").join("main");
    fs::create_dir_all(&main_dir).map_err(|e| e.to_string())?;
    fs::write(main_dir.join("AndroidManifest.xml"), manifest_xml).map_err(|e| e.to_string())?;

    let assets_dir = main_dir.join("assets").join("adon");
    fs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;

    let entry = if screens.contains_key("index") {
        "index".to_owned()
    } else {
        screens.keys().next().cloned().unwrap_or_else(|| "index".to_owned())
    };
    let bundle = CompiledAppBundle {
        protocol_version: 1,
        app_name: meta.name.clone(),
        app_id: meta.app_id.clone(),
        version: meta.version.clone(),
        entry,
        screens: screens.clone(),
    };
    let bundle_json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let bundle_path = assets_dir.join("app_bundle.json");
    fs::write(&bundle_path, bundle_json.as_bytes()).map_err(|e| e.to_string())?;

    let zip_path = assets_dir.join("adon_app.zip");
    package_python_bytecode(project_dir, &zip_path)?;

    let asset_manifest = AssetManifest {
        protocol_version: 1,
        app_id: meta.app_id.clone(),
        version: meta.version.clone(),
        screen_count: screens.len(),
        bundle_bytes: bundle_json.len() as u64,
    };
    fs::write(
        assets_dir.join("manifest.json"),
        serde_json::to_string_pretty(&asset_manifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

fn generate_manifest_xml(meta: &AppMetadata, release_mode: bool) -> String {
    let mut perm_lines = Vec::new();
    if !release_mode || !meta.network_allows.is_empty() {
        perm_lines.push("    <uses-permission android:name=\"android.permission.INTERNET\" />".to_owned());
    }
    for perm in &meta.permissions {
        let android_perm = match perm.as_str() {
            "camera" => Some("android.permission.CAMERA"),
            "location" => Some("android.permission.ACCESS_FINE_LOCATION"),
            "microphone" => Some("android.permission.RECORD_AUDIO"),
            "notifications" => Some("android.permission.POST_NOTIFICATIONS"),
            "photos" | "storage" => Some("android.permission.READ_MEDIA_IMAGES"),
            "bluetooth" => Some("android.permission.BLUETOOTH_CONNECT"),
            _ => None,
        };
        if let Some(p) = android_perm {
            perm_lines.push(format!("    <uses-permission android:name=\"{p}\" />"));
        }
    }
    let perm_block = if perm_lines.is_empty() { String::new() } else { format!("{}\n\n", perm_lines.join("\n")) };

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
{perm_block}    <uses-feature
        android:name="android.hardware.vulkan.level"
        android:version="1"
        android:required="false" />

    <application
        android:allowBackup="false"
        android:hardwareAccelerated="true"
        android:label="${{appLabel}}"
        android:supportsRtl="true"
        android:theme="@android:style/Theme.DeviceDefault.NoActionBar">
        <activity
            android:name="dev.adon.host.AdonActivity"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|keyboardHidden|uiMode"
            android:exported="true"
            android:windowSoftInputMode="adjustResize">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
"#
    )
}

fn package_python_bytecode(project_dir: &Path, out_zip: &Path) -> Result<(), String> {
    let python_runtime = discover_python_runtime(project_dir)
        .ok_or_else(|| "could not locate `python/adon` runtime package".to_owned())?;
    let py_exe =
        find_python_exe().ok_or_else(|| "missing `python` executable to compile `.pyc` bytecode".to_owned())?;

    let script = r#"
import os, py_compile, sys, tempfile, zipfile
from pathlib import Path

runtime_root = Path(sys.argv[1])
project_root = Path(sys.argv[2])
out_zip = Path(sys.argv[3])
out_zip.parent.mkdir(parents=True, exist_ok=True)

with tempfile.TemporaryDirectory() as tmp:
    tmp_path = Path(tmp)
    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        def add_tree(src_root: Path, base_rel: str):
            for f in sorted(src_root.rglob("*.py")):
                if "__pycache__" in f.parts:
                    continue
                rel = f.relative_to(src_root)
                pyc_rel = Path(base_rel) / rel.with_suffix(".pyc")
                pyc_out = tmp_path / pyc_rel
                pyc_out.parent.mkdir(parents=True, exist_ok=True)
                py_compile.compile(str(f), cfile=str(pyc_out), optimize=1, doraise=True)
                zf.write(pyc_out, pyc_rel.as_posix())

        add_tree(runtime_root, "adon")
        screens_dir = project_root / "screens"
        if screens_dir.is_dir():
            add_tree(screens_dir, "screens")
"#;

    let out = Command::new(&py_exe)
        .arg("-c")
        .arg(script)
        .arg(python_runtime.join("adon"))
        .arg(project_dir)
        .arg(out_zip)
        .output()
        .map_err(|e| format!("failed to run `{py_exe}`: {e}"))?;

    if !out.status.success() {
        return Err(format!("Python bytecode packaging failed:\n{}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(())
}

fn run_native_and_gradle_build(
    project_dir: &Path,
    out_dir: &Path,
    release_mode: bool,
    want_aab: bool,
) -> Result<PathBuf, String> {
    let mut missing = Vec::new();
    let targets = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(str::to_owned).collect::<Vec<_>>())
        .unwrap_or_default();
    if !targets.iter().any(|t| t == "aarch64-linux-android") {
        missing.push("Rust target `aarch64-linux-android` (`rustup target add aarch64-linux-android`)");
    }
    if Command::new("cargo-ndk").arg("--version").output().is_err() {
        missing.push("`cargo-ndk` (`cargo install cargo-ndk`)");
    }
    let sdk = discover_android_sdk();
    let ndk_path = sdk.as_ref().and_then(|s| latest_subdir(&s.join("ndk")).map(|v| s.join("ndk").join(v)));
    if ndk_path.is_none() {
        missing.push("Android NDK under `$ANDROID_HOME/ndk`");
    }
    let gradle_bin = discover_gradle(out_dir);
    if gradle_bin.is_none() {
        missing.push("`gradle` in PATH (or cached under `~/.gradle/wrapper/dists`)");
    }
    if !missing.is_empty() {
        return Err(format!("missing required Android build tools:\n  - {}", missing.join("\n  - ")));
    }

    let clean_out = strip_verbatim_prefix(out_dir.to_path_buf());
    let manifest = strip_verbatim_prefix(
        project_dir
            .ancestors()
            .chain(env::current_dir().ok().iter().flat_map(|p| p.ancestors()))
            .find_map(|anc| {
                let p = anc.join("platforms/android/rust/Cargo.toml");
                p.is_file().then_some(p)
            })
            .ok_or_else(|| "could not find `platforms/android/rust/Cargo.toml`".to_owned())?,
    );

    let jni_libs = clean_out.join("app/src/main/jniLibs");
    fs::create_dir_all(&jni_libs).map_err(|e| e.to_string())?;
    let mut ndk_cmd = Command::new("cargo");
    ndk_cmd.args([
        "ndk",
        "-t",
        "arm64-v8a",
        "-t",
        "x86_64",
        "-o",
        jni_libs.to_str().unwrap_or("jniLibs"),
        "build",
        "--manifest-path",
        manifest.to_str().unwrap_or("Cargo.toml"),
        "--no-default-features",
    ]);
    if let Some(sdk_dir) = &sdk {
        ndk_cmd.env("ANDROID_HOME", sdk_dir);
    }
    if let Some(ndk_dir) = &ndk_path {
        ndk_cmd.env("ANDROID_NDK_HOME", ndk_dir);
    }
    if release_mode {
        ndk_cmd.arg("--release");
    }
    let ndk_status = ndk_cmd.status().map_err(|e| format!("failed to run cargo ndk: {e}"))?;
    if !ndk_status.success() {
        return Err("`cargo ndk` cross-compilation failed".to_owned());
    }

    let task = match (release_mode, want_aab) {
        (false, false) => "assembleDebug",
        (true, false) => "assembleRelease",
        (false, true) => "bundleDebug",
        (true, true) => "bundleRelease",
    };
    let gradle_exe = gradle_bin.expect("checked above");
    println!("using gradle: {}", gradle_exe.display());
    let mut gradle_cmd = Command::new(&gradle_exe);
    gradle_cmd.args([task, "--no-daemon"]).current_dir(&clean_out);
    if let Some(sdk_dir) = &sdk {
        gradle_cmd.env("ANDROID_HOME", sdk_dir);
    }
    if let Some(jdk_home) = discover_valid_jdk17() {
        gradle_cmd.env("JAVA_HOME", jdk_home);
    }
    let gradle_status =
        gradle_cmd.status().map_err(|e| format!("failed to execute `{}`: {e}", gradle_exe.display()))?;
    if !gradle_status.success() {
        return Err(format!("Gradle task `{task}` failed"));
    }

    let expected_apk = clean_out.join(if release_mode {
        "app/build/outputs/apk/release/app-release.apk"
    } else {
        "app/build/outputs/apk/debug/app-debug.apk"
    });
    if expected_apk.is_file() {
        Ok(expected_apk)
    } else {
        Ok(clean_out.join("app/build/outputs"))
    }
}

fn strip_verbatim_prefix(path: PathBuf) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path
    }
}

fn discover_gradle(out_dir: &Path) -> Option<PathBuf> {
    let wrapper_name = if cfg!(windows) { "gradlew.bat" } else { "gradlew" };
    let wrapper = out_dir.join(wrapper_name);
    if wrapper.is_file() {
        return Some(strip_verbatim_prefix(wrapper));
    }

    let candidates: &[&str] = if cfg!(windows) { &["gradle.bat", "gradle.exe"] } else { &["gradle"] };
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            for bin in candidates {
                let p = dir.join(bin);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }

    let home = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")).map(PathBuf::from)?;
    let dists = home.join(".gradle/wrapper/dists");
    if dists.is_dir() {
        let mut found = Vec::new();
        for entry in WalkDir::new(&dists).max_depth(6).into_iter().filter_map(Result::ok) {
            let p = entry.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_file() && candidates.contains(&name) {
                found.push(p.to_path_buf());
            }
        }
        found.sort();
        // Prefer Gradle 8.x for AGP 8.7 compatibility.
        if let Some(g8) = found.iter().rev().find(|p| p.to_string_lossy().contains("gradle-8.")) {
            return Some(g8.clone());
        }
        if let Some(last) = found.pop() {
            return Some(last);
        }
    }
    None
}

fn discover_valid_jdk17() -> Option<PathBuf> {
    let java_bin = if cfg!(windows) { "java.exe" } else { "java" };
    let mut candidates = Vec::new();
    if let Ok(jh) = env::var("JAVA_HOME") {
        candidates.push(PathBuf::from(jh));
    }
    for base in [
        r"C:\Program Files\Microsoft",
        r"C:\Program Files\Eclipse Adoptium",
        r"C:\Program Files\Android\Android Studio",
        "/usr/lib/jvm",
    ] {
        let bp = Path::new(base);
        if let Ok(entries) = fs::read_dir(bp) {
            for e in entries.filter_map(Result::ok) {
                if e.path().is_dir() {
                    candidates.push(e.path());
                }
            }
        }
        if bp.join("jbr").is_dir() {
            candidates.push(bp.join("jbr"));
        }
    }

    for root in candidates {
        let exe = root.join("bin").join(java_bin);
        if !exe.is_file() {
            continue;
        }
        if let Ok(out) = Command::new(&exe).arg("-version").output() {
            if !out.status.success() {
                continue;
            }
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            if let Some(quoted) = text.split('"').nth(1) {
                if let Some(major_str) = quoted.split('.').next() {
                    if let Ok(major) = major_str.parse::<u32>() {
                        if major >= 17 && major != 1 {
                            return Some(root);
                        }
                    }
                }
            }
        }
    }
    None
}

fn find_python_exe() -> Option<String> {
    for bin in ["python", "python3"] {
        if Command::new(bin).arg("--version").output().is_ok_and(|o| o.status.success()) {
            return Some(bin.to_owned());
        }
    }
    None
}

fn discover_android_sdk() -> Option<PathBuf> {
    if let Ok(p) = env::var("ANDROID_HOME").or_else(|_| env::var("ANDROID_SDK_ROOT")) {
        let pb = PathBuf::from(p);
        if pb.is_dir() {
            return Some(pb);
        }
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        let pb = PathBuf::from(local).join("Android").join("Sdk");
        if pb.is_dir() {
            return Some(pb);
        }
    }
    None
}

fn latest_subdir(dir: &Path) -> Option<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names.pop()
}

fn discover_android_template(project_dir: &Path) -> Option<PathBuf> {
    search_ancestors(project_dir, "platforms/android/settings.gradle.kts")
        .and_then(|p| p.parent().map(Path::to_path_buf))
}

fn discover_python_runtime(project_dir: &Path) -> Option<PathBuf> {
    if let Some(env_path) = env::var_os("ADON_PYTHON_PATH") {
        let p = PathBuf::from(env_path);
        if p.join("adon/__init__.py").is_file() {
            return Some(p);
        }
    }
    search_ancestors(project_dir, "python/adon/__init__.py").and_then(|p| p.parent()?.parent().map(Path::to_path_buf))
}

fn search_ancestors(project_dir: &Path, marker: &str) -> Option<PathBuf> {
    let mut roots = vec![project_dir.to_path_buf()];
    if let Ok(cwd) = env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.to_path_buf());
        }
    }
    for start in roots {
        for anc in start.ancestors() {
            let candidate = anc.join(marker);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn copy_dir_filtered(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("failed to create `{}`: {e}", dst.display()))?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if matches!(name, "rust" | "build" | ".gradle" | ".idea" | ".git") {
            continue;
        }
        let target = dst.join(name);
        if path.is_dir() {
            copy_dir_filtered(&path, &target)?;
        } else {
            fs::copy(&path, &target)
                .map_err(|e| format!("failed copying `{}` -> `{}`: {e}", path.display(), target.display()))?;
        }
    }
    Ok(())
}
