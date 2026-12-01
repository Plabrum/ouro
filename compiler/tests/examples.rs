//! The example programs in `examples/`, through the real `ouro` binary.
//!
//! Every directory `examples/NAME/` must hold `main.ouro`,
//! `expected.stdout` and `README.md`, and:
//!
//! - `ouro run examples/NAME/main.ouro` exits 0, prints nothing on stderr,
//!   and prints exactly `expected.stdout`;
//! - `ouro check` on every `.ouro` file exits 0 and prints nothing, so no
//!   errors and no warnings;
//! - `ouro fmt --check examples/NAME` passes (the files are formatted);
//! - every `.ouro` file parses with the tree-sitter grammar with no ERROR or
//!   MISSING nodes (skipped with `OURO_SKIP_TREE_SITTER=1`, as in
//!   `editors.rs`).
//!
//! `UPDATE_SNAPSHOTS=1 cargo test` rewrites `expected.stdout`. Check every
//! rewritten file independently: these outputs are the examples' answers.
//!
//! Programs build into the shared target directory (`OURO_TARGET_DIR`, or
//! `~/repos/ouro-target`).

mod common;

use common::{repo_root, skip_tree_sitter, text, tree_sitter_problems};
use std::process::{Command, Output};

fn updating() -> bool {
    std::env::var_os("UPDATE_SNAPSHOTS").is_some_and(|v| v != "0" && !v.is_empty())
}

fn target_dir() -> String {
    std::env::var("OURO_TARGET_DIR").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        format!("{home}/repos/ouro-target")
    })
}

fn ouro(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ouro"))
        .args(args)
        .current_dir(repo_root())
        .env("OURO_TARGET_DIR", target_dir())
        .output()
        .expect("failed to run ouro")
}

/// Example directories, relative to the repo root (`examples/NAME`).
fn examples() -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(repo_root().join("examples"))
        .expect("can't read examples/")
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| format!("examples/{}", e.file_name().into_string().unwrap()))
        .filter(|d| !d.rsplit('/').next().unwrap().starts_with('.'))
        .collect();
    out.sort();
    out
}

/// The `.ouro` files in an example directory, relative to the repo root.
fn sources(dir: &str) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(repo_root().join(dir))
        .unwrap()
        .map(|e| e.unwrap())
        // `ouro run` keeps its build files in a `.ouro/` directory here.
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".ouro"))
        .map(|n| format!("{dir}/{n}"))
        .collect();
    out.sort();
    out
}

fn check_example(dir: &str, failures: &mut Vec<String>) {
    let root = repo_root();
    for file in ["main.ouro", "expected.stdout", "README.md"] {
        if !root.join(dir).join(file).is_file() {
            failures.push(format!("{dir}: missing {file}"));
        }
    }

    // Run, and compare stdout.
    let main = format!("{dir}/main.ouro");
    let out = ouro(&["run", &main]);
    let stdout = text(&out.stdout);
    if !out.status.success() || !out.stderr.is_empty() {
        failures.push(format!(
            "{main}: `ouro run` should succeed with no stderr, got {}\nstderr:\n{}",
            out.status,
            text(&out.stderr)
        ));
    }
    let expected_path = root.join(dir).join("expected.stdout");
    if updating() {
        std::fs::write(&expected_path, &stdout).unwrap();
    } else if let Ok(expected) = std::fs::read_to_string(&expected_path) {
        if expected != stdout {
            failures.push(format!(
                "{main}: output differs from {dir}/expected.stdout\n--- expected\n{expected}--- actual\n{stdout}"
            ));
        }
    }

    // No errors and no warnings.
    for file in sources(dir) {
        let out = ouro(&["check", &file]);
        if !out.status.success() || !out.stdout.is_empty() || !out.stderr.is_empty() {
            failures.push(format!(
                "{file}: `ouro check` should succeed with no warnings, got {}\n{}{}",
                out.status,
                text(&out.stdout),
                text(&out.stderr)
            ));
        }
    }

    // Formatted.
    let out = ouro(&["fmt", "--check", dir]);
    if !out.status.success() {
        failures.push(format!(
            "{dir}: `ouro fmt --check` failed ({}); run `ouro fmt {dir}`\n{}{}",
            out.status,
            text(&out.stdout),
            text(&out.stderr)
        ));
    }
}

#[test]
fn examples_run_check_and_are_formatted() {
    let all = examples();
    assert!(!all.is_empty(), "no examples found in examples/");
    // A few at a time: each one builds a program.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some(dir) = all.get(i) else { break };
                let mut mine = Vec::new();
                check_example(dir, &mut mine);
                failures.lock().unwrap().extend(mine);
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn examples_parse_with_tree_sitter() {
    if skip_tree_sitter() {
        return;
    }
    let problems: Vec<String> = examples()
        .iter()
        .flat_map(|dir| sources(dir))
        .flat_map(|file| tree_sitter_problems(&file))
        .collect();
    assert!(
        problems.is_empty(),
        "the tree-sitter grammar rejects part of an example; fix the grammar \
         (editors/tree-sitter-ouro/grammar.js):\n{}",
        problems.join("\n")
    );
}
