//! Shared helpers for integration tests: running the tree-sitter grammar
//! over Ouro files (used by `editors.rs` and `examples.rs`).
//!
//! Each test crate uses only some of these.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

pub fn grammar_dir() -> PathBuf {
    repo_root().join("editors/tree-sitter-ouro")
}

pub fn build_dir() -> PathBuf {
    grammar_dir().join("build")
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub fn run(cmd: &mut Command) -> Output {
    cmd.output()
        .unwrap_or_else(|e| panic!("failed to run {cmd:?}: {e}"))
}

pub fn on_path(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Whether to skip the tree-sitter checks. Without `OURO_SKIP_TREE_SITTER`
/// a missing CLI is a failure, so a machine without it can't pass silently.
pub fn skip_tree_sitter() -> bool {
    if std::env::var_os("OURO_SKIP_TREE_SITTER").is_some_and(|v| v == "1") {
        eprintln!("OURO_SKIP_TREE_SITTER=1: skipping the tree-sitter checks");
        return true;
    }
    assert!(
        on_path("tree-sitter"),
        "the `tree-sitter` CLI is not installed, so the tree-sitter grammar can't be checked.\n\
         Install it (https://tree-sitter.github.io), or set OURO_SKIP_TREE_SITTER=1 to skip."
    );
    false
}

/// Compile the parser to a shared library once per test run. The library
/// is written under a per-process name and renamed into place, so parallel
/// test runs don't see a half-written file.
pub fn parser_library() -> &'static Path {
    static LIB: OnceLock<PathBuf> = OnceLock::new();
    LIB.get_or_init(|| {
        let dir = build_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let lib = dir.join("ouro-test.so");
        let tmp = dir.join(format!("ouro-test-{}.so.tmp", std::process::id()));
        let src = grammar_dir().join("src");
        let out = run(Command::new("cc")
            .args(["-O2", "-std=c11", "-shared", "-fPIC", "-I"])
            .arg(&src)
            .arg(src.join("parser.c"))
            .arg(src.join("scanner.c"))
            .arg("-o")
            .arg(&tmp));
        assert!(
            out.status.success(),
            "compiling the tree-sitter parser failed:\n{}",
            text(&out.stderr)
        );
        std::fs::rename(&tmp, &lib).unwrap();
        lib
    })
}

/// A tree-sitter config with no parser directories, so the CLI uses only
/// the library we pass and doesn't warn about an unconfigured machine.
pub fn tree_sitter_config() -> PathBuf {
    let path = build_dir().join("tree-sitter-config.json");
    if !path.exists() {
        std::fs::create_dir_all(build_dir()).unwrap();
        std::fs::write(&path, "{\"parser-directories\": []}\n").unwrap();
    }
    path
}

/// Parse `file` (relative to the repo root) with the tree-sitter grammar and
/// return one message per ERROR or MISSING node, as `file:line:col: ...`.
pub fn tree_sitter_problems(file: &str) -> Vec<String> {
    let out = run(Command::new("tree-sitter")
        .arg("parse")
        .arg("--config-path")
        .arg(tree_sitter_config())
        .arg("-l")
        .arg(parser_library())
        .args(["--lang-name", "ouro", file])
        .current_dir(repo_root()));
    let tree = text(&out.stdout);
    let mut problems = Vec::new();
    for line in tree.lines() {
        let trimmed = line.trim_start();
        let kind = if trimmed.starts_with("(ERROR") {
            "unexpected syntax (ERROR node)".to_string()
        } else if let Some(rest) = trimmed.strip_prefix("(MISSING ") {
            let what = rest.split(" [").next().unwrap_or("").trim();
            format!("missing {what} (MISSING node)")
        } else {
            continue;
        };
        let pos =
            position(trimmed).map_or("?:?".to_string(), |(r, c)| format!("{}:{}", r + 1, c + 1));
        problems.push(format!("{file}:{pos}: {kind}"));
    }
    if problems.is_empty() && !out.status.success() {
        problems.push(format!(
            "{file}: `tree-sitter parse` failed ({}):\n{}{}",
            out.status,
            tree,
            text(&out.stderr)
        ));
    }
    problems
}

/// The first `[row, col]` in a line of `tree-sitter parse` output.
pub fn position(line: &str) -> Option<(usize, usize)> {
    let start = line.find('[')?;
    let end = start + line[start..].find(']')?;
    let (row, col) = line[start + 1..end].split_once(',')?;
    Some((row.trim().parse().ok()?, col.trim().parse().ok()?))
}
