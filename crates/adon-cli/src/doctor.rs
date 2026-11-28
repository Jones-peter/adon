use serde::Serialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Serialize)]
struct CheckItem {
    name: String,
    ok: bool,
    detail: String,
}

#[derive(Serialize)]
struct DoctorReport {
    os: String,
    arch: String,
    checks: Vec<CheckItem>,
}

fn probe(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if text.is_empty() {
        Some(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    } else {
        Some(text)
    }
}

fn detect_jdk() -> (bool, String) {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(jh) = env::var("JAVA_HOME") {
        candidates.push(PathBuf::from(jh));
    }
    for base in [
        r"C:\Program Files\Microsoft",
        r"C:\Program Files\Eclipse Adoptium",
        r"C:\Program Files\Android\Android Studio",
        "/usr/lib/jvm",
    ] {
        let base_path = Path::new(base);
        if let Ok(entries) = fs::read_dir(base_path) {
            for e in entries.filter_map(Result::ok) {
                let p = e.path();
                if p.is_dir() {
                    candidates.push(p);
                }
            }
        }
        if base_path.join("jbr").is_dir() {
            candidates.push(base_path.join("jbr"));
        }
    }

    let java_bin = if cfg!(windows) { "java.exe" } else { "java" };
    let mut old_jdk: Option<String> = None;
    for root in candidates {
        let exe = root.join("bin").join(java_bin);
        if exe.is_file() {
            if let Some(ver) = probe(exe.to_str().unwrap_or("java"), &["-version"]) {
                let first = ver.lines().next().unwrap_or("JDK found").to_owned();
                let major = parse_java_major(&first).unwrap_or(0);
                if major >= 17 {
                    return (true, format!("{first} at {}", root.display()));
                }
                old_jdk
                    .get_or_insert_with(|| format!("{first} at {} — need JDK 17+ for Gradle/AGP 8.7", root.display()));
            }
        }
    }

    if let Some(found) = old_jdk {
        return (false, found);
    }

    (
        false,
        "JDK 17+ not configured in JAVA_HOME (needed for local Gradle builds; GitHub Actions builds APKs automatically)"
            .to_owned(),
    )
}

fn parse_java_major(version_line: &str) -> Option<u32> {
    let quoted = version_line.split('"').nth(1)?;
    let first_part = quoted.split('.').next()?;
    let major: u32 = first_part.parse().ok()?;
    if major == 1 {
        quoted.split('.').nth(1)?.parse().ok()
    } else {
        Some(major)
    }
}

fn detect_android_sdk() -> Option<PathBuf> {
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(p) = env::var(var) {
            let pb = PathBuf::from(p);
            if pb.is_dir() {
                return Some(pb);
            }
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

fn latest_dir_entry(dir: &Path) -> Option<String> {
    let mut items: Vec<String> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    items.sort();
    items.pop()
}

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("USAGE:\n    adon doctor [--json]");
        return 0;
    }
    let json_mode = args.iter().any(|a| a == "--json");

    let mut checks = Vec::new();
    checks.push(CheckItem {
        name: "adon CLI".to_owned(),
        ok: true,
        detail: format!("{} ({}/{})", env!("CARGO_PKG_VERSION"), env::consts::OS, env::consts::ARCH),
    });

    let py_ver = probe("python", &["--version"]).or_else(|| probe("python3", &["--version"]));
    checks.push(CheckItem {
        name: "Python runtime".to_owned(),
        ok: py_ver.is_some(),
        detail: py_ver.unwrap_or_else(|| "missing Python 3.11+".to_owned()),
    });

    let rust_ver = probe("rustc", &["--version"]);
    checks.push(CheckItem {
        name: "Rust contributor toolchain".to_owned(),
        ok: true,
        detail: rust_ver.unwrap_or_else(|| {
            "not installed (optional — app developers using prebuilt SDK do not need Rust)".to_owned()
        }),
    });

    let (jdk_ok, jdk_detail) = detect_jdk();
    checks.push(CheckItem { name: "Java JDK (Android)".to_owned(), ok: jdk_ok, detail: jdk_detail });

    let sdk_opt = detect_android_sdk();
    let adb_exists = sdk_opt
        .as_ref()
        .is_some_and(|s| s.join("platform-tools").join(if cfg!(windows) { "adb.exe" } else { "adb" }).is_file())
        || probe("adb", &["version"]).is_some();

    let sdk_detail = match &sdk_opt {
        Some(sdk) => {
            let platform = latest_dir_entry(&sdk.join("platforms")).unwrap_or_else(|| "missing".to_owned());
            let ndk = latest_dir_entry(&sdk.join("ndk")).unwrap_or_else(|| "missing".to_owned());
            format!(
                "SDK at {} (adb={}, platform={}, ndk={})",
                sdk.display(),
                if adb_exists { "ok" } else { "missing" },
                platform,
                ndk
            )
        }
        None => "Android SDK not found (`ANDROID_HOME` unset)".to_owned(),
    };
    let sdk_ready = sdk_opt.as_ref().is_some_and(|s| {
        latest_dir_entry(&s.join("platforms")).is_some() && latest_dir_entry(&s.join("ndk")).is_some()
    });
    checks.push(CheckItem { name: "Android SDK & NDK".to_owned(), ok: sdk_ready || adb_exists, detail: sdk_detail });

    let rust_targets = probe("rustup", &["target", "list", "--installed"]).unwrap_or_default();
    let has_arm64 = rust_targets.lines().any(|l| l.trim() == "aarch64-linux-android");
    let has_x64 = rust_targets.lines().any(|l| l.trim() == "x86_64-linux-android");
    let has_cargo_ndk = probe("cargo-ndk", &["--version"]).is_some();
    checks.push(CheckItem {
        name: "Rust Android cross-targets".to_owned(),
        ok: has_arm64 && has_x64 && has_cargo_ndk,
        detail: format!(
            "aarch64-linux-android={}, x86_64-linux-android={}, cargo-ndk={}",
            if has_arm64 { "ok" } else { "missing" },
            if has_x64 { "ok" } else { "missing" },
            if has_cargo_ndk { "ok" } else { "missing" }
        ),
    });

    if env::consts::OS == "macos" {
        let xcode = probe("xcodebuild", &["-version"]).map(|s| s.replace('\n', " "));
        checks.push(CheckItem {
            name: "iOS Xcode toolchain".to_owned(),
            ok: xcode.is_some(),
            detail: xcode.unwrap_or_else(|| "Xcode not installed".to_owned()),
        });
    } else {
        checks.push(CheckItem {
            name: "iOS workflow (no MacBook needed)".to_owned(),
            ok: true,
            detail: "use `adon Go` via QR for live iPhone testing + `adon build ios --cloud` for signed .ipa builds"
                .to_owned(),
        });
    }

    if json_mode {
        let report = DoctorReport { os: env::consts::OS.to_owned(), arch: env::consts::ARCH.to_owned(), checks };
        println!("{}", serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_owned()));
    } else {
        println!("Doctor summary:");
        for item in &checks {
            let mark = if item.ok { "[ok]" } else { "[!]" };
            println!("{mark} {} ({})", item.name, item.detail);
        }
    }

    0
}
