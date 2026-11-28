//! `adon`: command-line tool for creating, checking, running, and building adon apps.

#![forbid(unsafe_code)]

mod build;
mod check;
mod doctor;
mod new;
mod run;

use std::env;
use std::process;

fn print_help() {
    println!(
        "\
adon {} — Python + Rust cross-platform app framework CLI

USAGE:
    adon <COMMAND> [OPTIONS]

COMMANDS:
    new <name>          Scaffold a new 4-file adon project
    check [path]        Validate adon.toml, .adon markup, .adon.css, and pairings
    run [path]          Check and launch an adon app in the local GPU harness
    build <target>      Stage or build platform artifacts (e.g. `adon build android`)
    doctor              Check local toolchains, SDK readiness, and mobile targets
    version             Print version information
    help                Print this help message

OPTIONS:
    --json              Emit machine-readable JSON output (supported by check, doctor)
    -h, --help          Print help
    -V, --version       Print version",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        process::exit(0);
    }

    let code = match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            0
        }
        "-V" | "--version" | "version" => {
            println!("adon {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "new" => new::run(&args[1..]),
        "check" => check::run(&args[1..]),
        "run" => run::run(&args[1..]),
        "build" => build::run(&args[1..]),
        "doctor" => doctor::run(&args[1..]),
        unknown => {
            eprintln!("error: unknown command `{unknown}`\n  help: run `adon --help` to see available commands");
            2
        }
    };
    process::exit(code);
}
