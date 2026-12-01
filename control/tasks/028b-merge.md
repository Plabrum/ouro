# 028b: Merge `mvp` into the text-example branch

Task 028 (`chars`/`split`/`parse_int` built-ins and `examples/report`; see
`control/tasks/028-text-example.md` Result) is finished on this branch.
Task 026 (optional flattening through generics, `control/tasks/026-generic-optionals.md`
Result) landed on `mvp` meanwhile. A `git merge mvp` is **already in progress**
in this worktree and conflicts in `compiler/src/codegen/rust.rs`.

Resolve it keeping both sides' behaviour (026's `conv`/canonical-optional
handling and 028's new built-ins), make the full suite green on the merged
result (`CARGO_BUILD_JOBS=2 cargo test`, clippy `-D warnings`, `fmt --check`),
commit the merge, add a short `## Result` here, and print IMPLEMENTER DONE.
Merge only: no new features.

## Result

Merged `mvp` (task 026) into `task/028-text-example`. The only conflict was
the `Builtin::Join` arm in `compiler/src/codegen/rust.rs`: mvp had already
changed `ordered_call` to take a fifth argument and I kept that form. I kept
028's `Chars`, `Split` and `ParseInt` arms and moved them to the five-argument
call. The duplicate `Join` arm from the 028 side is dropped. No other changes.

Checked: `CARGO_BUILD_JOBS=2 cargo test` passes, `cargo clippy --all-targets
-- -D warnings` and `cargo fmt --check` are clean, and all eight programs under
`examples/` (including `report`) match their `expected.stdout`.
