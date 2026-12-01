# 010b: Merge `mvp` into the records branch

Task 010 (records, newtypes, aliases; see `control/tasks/010-records.md`,
including its Result section) is finished on this branch, but it was
branched before tasks 016 (v0 cleanup) and 017 (f-string format specs)
landed on `mvp`. `git merge mvp` conflicts in:

- `compiler/src/sema/check.rs` (017's format-spec checks in f-string
  checking vs 010's record changes; 016's `str()`/`len` changes)
- `compiler/src/sema/resolve.rs`
- `editors/tree-sitter-ouro/queries/highlights.scm`
- `editors/tree-sitter-ouro/src/parser.c` (generated: don't hand-merge;
  resolve `grammar.js` and regenerate with `tree-sitter generate`)

## Do

1. `git merge mvp`. Resolve every conflict keeping **both** sides'
   behaviour: everything from 010, everything from 016 and 017. Read both
   task files' Result sections (`control/tasks/016-v0-cleanup.md`,
   `control/tasks/017-format-specs.md`) to know what each side intended.
2. Regenerate the tree-sitter parser from the merged `grammar.js`.
3. Full suite green on the merged result: `cargo test`,
   `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
   No snapshot should need changing; if one does, explain why in your
   Result.
4. Commit the merge. Add a short `## Result` at the bottom of this file.

Don't add features or refactor. This is a merge only.

## Result

Merged `mvp` into `task/010-records`. Conflicts resolved keeping both sides:

- `sema/resolve.rs`: both builtins kept (`Replace` from 010's side, `Len` from 016); `Builtin::ALL` is now 11 entries.
- `sema/check.rs`: f-string checking keeps 010's value-note diagnostic for non-printable values plus 017's `format_spec` check; `name()` keeps 010's `&Expr` signature, and `format_spec` is added alongside.
- `highlights.scm`: builtin list now includes both `"replace"` and `"len"`.
- `parser.c`: not hand-merged; regenerated with `tree-sitter generate` from the merged `grammar.js`. `tree-sitter test` passes (28 corpus cases).

`cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are all clean. No snapshots changed.
