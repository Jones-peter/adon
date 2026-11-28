use adon_compiler::{check_markup, check_style, Diagnostic, Position};
use serde::Serialize;
use std::fs;
use std::path::Path;
use walkdir::{DirEntry, WalkDir};

#[derive(Serialize)]
struct CheckReport {
    files_checked: usize,
    errors: Vec<Diagnostic>,
}

fn is_ignored_dir(entry: &DirEntry) -> bool {
    if !entry.file_type().is_dir() {
        return false;
    }
    matches!(entry.file_name().to_str(), Some(".git" | "target" | ".venv" | "node_modules" | "site" | "__pycache__"))
}

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("USAGE:\n    adon check [path] [--json]");
        return 0;
    }

    let json_mode = args.iter().any(|a| a == "--json");
    let target = args.iter().find(|a| !a.starts_with('-')).map(String::as_str).unwrap_or(".");

    let root = Path::new(target);
    if !root.exists() {
        let diag = Diagnostic::new(target, Position::new(1, 1), format!("path `{target}` does not exist"));
        emit(&[diag], 0, json_mode);
        return 1;
    }

    let mut errors = Vec::new();
    let mut files_checked = 0usize;

    let manifest_path = root.join("adon.toml");
    if !manifest_path.is_file() {
        errors.push(
            Diagnostic::new(
                manifest_path.to_string_lossy(),
                Position::new(1, 1),
                "missing `adon.toml` project manifest",
            )
            .with_help("run `adon new <dir>` or create an `adon.toml` file with `[app]`"),
        );
    } else {
        files_checked += 1;
        match fs::read_to_string(&manifest_path) {
            Ok(raw) => match raw.parse::<toml::Table>() {
                Ok(table) => {
                    let has_name = table
                        .get("app")
                        .and_then(toml::Value::as_table)
                        .and_then(|app| app.get("name"))
                        .and_then(toml::Value::as_str)
                        .is_some_and(|s| !s.trim().is_empty());
                    if !has_name {
                        errors.push(
                            Diagnostic::new(
                                manifest_path.to_string_lossy(),
                                Position::new(1, 1),
                                "`adon.toml` must define a non-empty `[app].name`",
                            )
                            .with_help("add `[app]\\nname = 'MyApp'`"),
                        );
                    }
                }
                Err(err) => {
                    errors.push(Diagnostic::new(
                        manifest_path.to_string_lossy(),
                        Position::new(1, 1),
                        format!("invalid `adon.toml`: {err}"),
                    ));
                }
            },
            Err(err) => {
                errors.push(Diagnostic::new(
                    manifest_path.to_string_lossy(),
                    Position::new(1, 1),
                    format!("failed to read `adon.toml`: {err}"),
                ));
            }
        }
    }

    for entry in WalkDir::new(root).into_iter().filter_entry(|e| !is_ignored_dir(e)).filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let display_path = path.to_string_lossy().replace('\\', "/");

        if name.ends_with(".adon") {
            files_checked += 1;
            match fs::read_to_string(path) {
                Ok(src) => {
                    if let Err(mut diags) = check_markup(&display_path, &src) {
                        errors.append(&mut diags);
                    }
                }
                Err(err) => errors.push(Diagnostic::new(
                    &display_path,
                    Position::new(1, 1),
                    format!("could not read file: {err}"),
                )),
            }

            let in_screens = path.components().any(|c| c.as_os_str() == "screens");
            // Layout files describe navigation only, so they need no Python pair.
            let is_layout = path.file_stem().is_some_and(|s| s.to_string_lossy().starts_with("_layout"));
            if in_screens && !is_layout && !path.with_extension("py").exists() {
                let expected_py = path.with_extension("py");
                errors.push(
                    Diagnostic::new(
                        &display_path,
                        Position::new(1, 1),
                        "screen markup is missing its paired `.py` file",
                    )
                    .with_help(format!("create `{}`", expected_py.to_string_lossy().replace('\\', "/"))),
                );
            }
        } else if name.ends_with(".adon.css") {
            files_checked += 1;
            match fs::read_to_string(path) {
                Ok(src) => {
                    if let Err(mut diags) = check_style(&display_path, &src) {
                        errors.append(&mut diags);
                    }
                }
                Err(err) => errors.push(Diagnostic::new(
                    &display_path,
                    Position::new(1, 1),
                    format!("could not read file: {err}"),
                )),
            }
        }
    }

    emit(&errors, files_checked, json_mode);
    if errors.is_empty() {
        0
    } else {
        1
    }
}

fn emit(errors: &[Diagnostic], files_checked: usize, json_mode: bool) {
    if json_mode {
        let report = CheckReport { files_checked, errors: errors.to_vec() };
        println!("{}", serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_owned()));
        return;
    }

    for err in errors {
        eprintln!("{err}");
    }
    if errors.is_empty() {
        println!("checked {files_checked} files, 0 errors");
    } else {
        eprintln!("checked {files_checked} files, {} error(s)", errors.len());
    }
}
