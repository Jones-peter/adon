use serde::Serialize;
use std::env;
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

    let adb_ver = probe("adb", &["version"]).map(|s| s.lines().next().unwrap_or("found").to_owned());
    let android_home = env::var("ANDROID_HOME").ok().or_else(|| env::var("ANDROID_SDK_ROOT").ok());
    checks.push(CheckItem {
        name: "Android toolchain".to_owned(),
        ok: adb_ver.is_some() || android_home.is_some(),
        detail: match (android_home, adb_ver) {
            (Some(sdk), Some(adb)) => format!("SDK at {sdk}; {adb}"),
            (Some(sdk), None) => format!("SDK at {sdk} (adb not in PATH)"),
            (None, Some(adb)) => format!("{adb} (set ANDROID_HOME for standalone builds)"),
            (None, None) => {
                "not found (optional until Phase 3 standalone Android builds; `adon Go` QR works without SDK)"
                    .to_owned()
            }
        },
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
            let mark = if item.ok { "[✓]" } else { "[!]" };
            println!("{mark} {} ({})", item.name, item.detail);
        }
    }

    0
}
