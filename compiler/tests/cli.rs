//! Command-line usage: `--help` and unknown options.

use std::process::{Command, Output};

fn ouro(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ouro"))
        .args(args)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output()
        .expect("failed to run ouro")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn help_after_any_command_prints_the_usage() {
    let top = ouro(&["--help"]);
    assert_eq!(top.status.code(), Some(0));
    let usage = text(&top.stdout);
    assert!(usage.starts_with("usage: ouro"), "{usage}");
    for command in ["check", "fmt", "lsp", "run", "build", "emit"] {
        for flag in ["--help", "-h"] {
            let out = ouro(&[command, flag]);
            assert_eq!(out.status.code(), Some(0), "ouro {command} {flag}");
            let help = text(&out.stdout);
            assert!(
                help.starts_with(&format!("usage: ouro {command}")),
                "ouro {command} {flag}: {help}"
            );
            assert_ne!(help, usage, "ouro {command} {flag}");
            assert!(out.stderr.is_empty(), "ouro {command} {flag}");
        }
    }
    // Next to other arguments too.
    let out = ouro(&["fmt", "--check", "--help"]);
    assert_eq!(out.status.code(), Some(0));
    let help = text(&out.stdout);
    assert!(help.starts_with("usage: ouro fmt [--check]"), "{help}");
    assert!(help.contains("--check   "), "{help}");
    let build = text(&ouro(&["build", "-h"]).stdout);
    assert!(build.contains("-o <output>"), "{build}");
}

#[test]
fn unknown_options_are_usage_errors_not_files() {
    for args in [
        &["fmt", "--x"][..],
        &["fmt", "--x", "tests/fixtures/pass"],
        &["check", "--x", "tests/fixtures/pass"],
        &["check", "tests/fixtures/pass", "--x"],
        &["run", "--x"],
        &["build", "--check", "tests/fixtures/pass/str_len.ouro"],
        &["emit", "-x"],
        &["lsp", "--x"],
    ] {
        let out = ouro(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let err = text(&out.stderr);
        let bad = args.iter().find(|a| a.starts_with('-')).unwrap();
        assert!(
            err.starts_with(&format!("error: unknown option `{bad}`\n")),
            "{args:?}: {err}"
        );
        assert!(!err.contains("can't read"), "{args:?}: {err}");
    }
}

#[test]
fn known_options_still_work() {
    let out = ouro(&["fmt", "--check", "tests/fixtures/pass"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    // `-o`'s value is a path even if it starts with `-`; here the build
    // fails on the missing source instead.
    let out = ouro(&["build", "missing.ouro", "-o", "-weird"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("can't read `missing.ouro`"));
}
