use crate::check;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!(
            "\
USAGE:
    adon run [path]

DESCRIPTION:
    Checks `.adon`, `.adon.css`, and `adon.toml`, compiles the screen, and launches
    the local GPU desktop harness (`adon-desktop`) with live embedded Python."
        );
        return 0;
    }

    let target = args.iter().find(|a| !a.starts_with('-')).map(String::as_str).unwrap_or(".");
    let check_code = check::run(&[target.to_owned()]);
    if check_code != 0 {
        return check_code;
    }

    let Some(runner) = find_desktop_runner(Path::new(target)) else {
        eprintln!(
            "error: could not locate `adon-desktop` GPU host binary\n  help: build it with `cargo build --release -p adon-desktop`"
        );
        return 1;
    };

    match Command::new(&runner).args(["--app", target]).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(err) => {
            eprintln!("error launching `{}`: {err}", runner.display());
            1
        }
    }
}

fn find_desktop_runner(project_dir: &Path) -> Option<PathBuf> {
    let bin_name = if cfg!(windows) { "adon-desktop.exe" } else { "adon-desktop" };

    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join(bin_name);
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }

    for base in [env::current_dir().ok(), Some(project_dir.to_path_buf())] {
        let Some(start) = base else {
            continue;
        };
        for anc in start.ancestors() {
            for rel in ["target/release", "target/debug"] {
                let candidate = anc.join(rel).join(bin_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    Some(PathBuf::from(bin_name))
}
