# 012b: Finish lists and tuples (continue from a WIP commit)

Task `control/tasks/012-lists-tuples.md` is the spec; read it in full. A
first implementer did most of it and stopped at a usage limit. Its work is
the last commit on this branch ("012: WIP ..."). It builds. Fixtures exist
(`pass/`: comprehensions, list_eq, list_index_optional, lists_basic,
range_basic, sum_empty, tuples; `fail/`: comprehension_shadowing,
empty_list_no_type, list_builtins_misuse, list_float_eq,
list_index_used_as_int, list_mixed_types, sum_of_str, tuple_index) but
**none of them have `.stdout`/`.stderr` snapshots yet**, and it's unknown
which layers are finished.

## Do

1. Audit: run `cargo test` and work out what from task 012 is missing or
   broken in each layer (parser, checker, codegen/runtime, tree-sitter +
   queries + parity, formatter, LSP hover on comprehension variables).
   Write the audit as a short checklist at the bottom of this file first.
2. Finish the missing pieces; generate and **review by eye** every snapshot.
3. Do the performance smoke test from task 012 and record the time.
4. Task 010 (records) is being merged into `mvp` concurrently. When you're
   otherwise done, `git merge mvp` into this branch, resolve conflicts
   keeping both sides (regenerate tree-sitter's `src/parser.c` from the
   merged `grammar.js` rather than hand-merging it), and make the full suite
   green on the merged result.
5. `## Result` at the bottom of `012-lists-tuples.md`, covering the whole
   task (both implementers' work), with judgment calls.

Keep your context small: read only the parts of files you need (grep,
`sed -n`), don't dump whole large files or generated files.

## Audit (012b)

State at start: `cargo test` green except the fixture tests (no snapshots).

- [x] Parser/AST, checker, codegen/runtime: complete; all fixtures run correctly.
- [x] Formatter: breaks lists/tuples/comprehensions correctly, keeps comments; only fixtures `tests/fmt/lists`, `list_comments` were missing -> added.
- [x] LSP hover on comprehension variables: implemented + unit test present.
- [x] tree-sitter grammar done and parity passes; corpus tests missing -> added `test/corpus/lists.txt`; queries lacked `tuple` highlight and list/tuple/comprehension folds/indents -> added.
- [x] Snapshots for the 15 fixtures -> generated and reviewed by eye.
- [x] Perf smoke test -> added `pass/list_perf`.
