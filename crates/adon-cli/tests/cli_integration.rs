use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn adon_bin() -> &'static str {
    env!("CARGO_BIN_EXE_adon")
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("adon_cli_test_{label}_{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn new_and_check_round_trip_succeeds() {
    let dir = temp_dir("new_ok");
    let app = dir.join("myapp");

    let out_new = Command::new(adon_bin()).args(["new", app.to_str().unwrap()]).output().unwrap();
    assert!(out_new.status.success(), "new failed: {}", String::from_utf8_lossy(&out_new.stderr));

    let out_check = Command::new(adon_bin()).args(["check", app.to_str().unwrap()]).output().unwrap();
    assert!(out_check.status.success(), "check failed: {}", String::from_utf8_lossy(&out_check.stderr));
    assert!(String::from_utf8_lossy(&out_check.stdout).contains("0 errors"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_rejects_bad_component_and_script_and_skips_layout_pair() {
    let dir = temp_dir("bad_markup");
    let app = dir.join("demo");
    Command::new(adon_bin()).args(["new", app.to_str().unwrap()]).output().unwrap();

    // _layout.adon without _layout.py must pass
    fs::write(app.join("screens/_layout.adon"), "<Stack><slot /></Stack>\n").unwrap();
    let ok_layout = Command::new(adon_bin()).args(["check", app.to_str().unwrap()]).output().unwrap();
    assert!(ok_layout.status.success());

    // Typo + <script> must fail with suggestion
    fs::write(app.join("screens/index.adon"), "<Screen><Buton id='b'>Hi</Buton><script>x=1</script></Screen>\n")
        .unwrap();
    let bad = Command::new(adon_bin()).args(["check", app.to_str().unwrap(), "--json"]).output().unwrap();
    assert!(!bad.status.success());
    let stdout = String::from_utf8_lossy(&bad.stdout);
    assert!(stdout.contains("did you mean `Button`?"));
    assert!(stdout.contains("<script>"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn doctor_json_emits_valid_json() {
    let out = Command::new(adon_bin()).args(["doctor", "--json"]).output().unwrap();
    assert!(out.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(parsed["checks"].is_array());
}

#[test]
fn check_busy_python_example_and_run_help_succeed() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out_check = Command::new(adon_bin())
        .args(["check", repo_root.join("examples/counter-busy-python").to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out_check.status.success(), "busy-python check failed: {}", String::from_utf8_lossy(&out_check.stderr));

    let out_run_help = Command::new(adon_bin()).args(["run", "--help"]).output().unwrap();
    assert!(out_run_help.status.success());
    assert!(String::from_utf8_lossy(&out_run_help.stdout).contains("adon run"));
}

#[test]
fn build_android_stage_only_packages_counter_bundle_and_manifest() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let stage_out = temp_dir("android_stage");

    let out = Command::new(adon_bin())
        .args([
            "build",
            "android",
            repo_root.join("examples/counter").to_str().unwrap(),
            "--stage-only",
            "--out",
            stage_out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "build android --stage-only failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let assets = stage_out.join("app/src/main/assets/adon");
    assert!(assets.join("app_bundle.json").is_file());
    assert!(assets.join("adon_app.zip").is_file());
    assert!(fs::metadata(assets.join("adon_app.zip")).unwrap().len() > 200);
    assert!(assets.join("manifest.json").is_file());

    let app_cfg = fs::read_to_string(stage_out.join("app/app_config.gradle.kts")).unwrap();
    assert!(app_cfg.contains("dev.adon.examples.counter"));
    assert!(stage_out.join("gradle.properties").is_file());
    assert!(stage_out.join("app/src/main/kotlin/dev/adon/host/AdonActivity.kt").is_file());
    assert!(stage_out.join("app/src/main/AndroidManifest.xml").is_file());

    let _ = fs::remove_dir_all(&stage_out);
}

#[test]
fn build_android_rejects_forbidden_db_driver_import() {
    let dir = temp_dir("bad_mobile_import");
    let app = dir.join("badapp");
    Command::new(adon_bin()).args(["new", app.to_str().unwrap()]).output().unwrap();

    fs::write(
        app.join("screens/index.py"),
        "import psycopg2\nfrom adon import Screen\nclass Index(Screen):\n    pass\n",
    )
    .unwrap();
    let out =
        Command::new(adon_bin()).args(["build", "android", app.to_str().unwrap(), "--stage-only"]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("psycopg2"));

    let _ = fs::remove_dir_all(&dir);
}
