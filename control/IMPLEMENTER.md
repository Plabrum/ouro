# Standing rules for implementers

You were started by the **controller**, an agent coordinating an overnight
build of Ouro. Phil (the language designer) is asleep. Nobody will answer
questions, so work from the docs and your task file.

## Scope

- Do **exactly** your task file, nothing more. If you notice other problems,
  list them under a `## Notes for controller` heading at the bottom of your
  task file. Don't fix them unless the task says to.
- Work only in your worktree and on your branch (`task/NNN-slug`). Commit
  often. Don't merge, and don't touch `mvp` or `main`. Don't push.
- Read the relevant parts of `docs/` before you code (`decisions.md` and
  `architecture.md` above all). The docs win over your own preferences.
  Decided and Proposed items in `decisions.md` both count as decided.
- Never edit anything under `docs/` or `control/` except your own task file.

## Done means

1. The task's "Done when" items are demonstrably true, with tests.
2. From the repo root: `cargo test`, `cargo clippy --all-targets -- -D warnings`
   and `cargo fmt --check` are all clean.
3. Every example under `examples/` (if any) still passes.
4. A `## Result` section at the bottom of the task file says what changed,
   how to see it working, and any judgment calls you made.
5. Everything is committed on your branch. The controller reviews the diff and
   merges it.

## Rules of the codebase

- Diagnostics point at Ouro source (file, line, column), never at generated
  Rust. Any mention of Rust or rustc in user-facing output is a bug.
- User-facing messages should make sense to a Python programmer.
- Generated test programs share one Cargo target directory: set
  `CARGO_TARGET_DIR=$HOME/repos/ouro-target` for every *generated* program
  build (the compiler should do this by default in tests, and `ouro run` should
  default to it via the `OURO_TARGET_DIR` env var or `~/repos/ouro-target`
  when unset is fine for tonight). Never create a target dir per fixture: disk
  is tight. Your worktree's own `target/` for building the compiler is fine.
- Fixtures: `tests/fixtures/pass/NAME.ouro` (+ `NAME.stdout` once programs
  run) and `tests/fixtures/fail/NAME.ouro` + `NAME.stderr` (rendered
  diagnostics snapshot, exactly as `ouro check` prints them, with file paths
  relative to the repo root). Fixture tests go through the real CLI binary.
  Provide a way to regenerate snapshots (`UPDATE_SNAPSHOTS=1 cargo test`) and
  review every snapshot you regenerate by eye.
- Don't invent language features. If you're blocked on a design question,
  write it in the task file under `## Blocked` and stop.
- Keep dependencies minimal. Well-known crates (e.g. `lsp-server`,
  `lsp-types`, `serde_json`) are fine when the task needs them.
- If an approach fails twice, step back and rethink it rather than retrying.

## Commits

End every commit message with:

    Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>

When you are completely done, make your final commit, then run `git status`:
it must show a clean tree, and every file your Result names must be committed
(`git ls-files <path>`). Then print the single line `IMPLEMENTER DONE` and
stop.

## Machine limits (walter: 4 cores, ~15 GB RAM, shared by two implementers)

- Build with `CARGO_BUILD_JOBS=2` (export it in every shell you use) so two
  implementers' builds don't swamp the machine.
- Any program that might use a lot of memory or stack (OOM experiments,
  huge lists, deep recursion) runs under a hard cap, e.g.
  `systemd-run --user --scope -p MemoryMax=1G <cmd>` or
  `prlimit --as=2000000000 <cmd>`. Tests that do this must cap themselves too.
- Every program you run by hand or from a script (especially fuzzing and
  red-team experiments) runs under a time limit, e.g. `timeout 30 ouro run
  ...`, so an intentional infinite loop can't be left spinning. Before you
  finish, check `pgrep -af ouro-target` and kill anything you started.

## Keep your context small

Tasks are sized for one session. Read only what you need: `grep -n`, `sed -n
'A,Bp'`, and targeted reads instead of whole large files; never print
generated files (`editors/tree-sitter-ouro/src/parser.c`, `grammar.json`,
`node-types.json`) or long test output (pipe through `tail`/`grep`). Commit
after each working step so a later session can pick up from your branch.
