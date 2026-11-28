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
