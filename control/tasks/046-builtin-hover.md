# 046: LSP hover for built-ins and `Date` fields

Read `control/IMPLEMENTER.md`. Task 044 found that hovering a built-in
function (`len`, `split`, `min`, `checked_pow`, …) or a `Date` field
(`.year`, `.weekday`) shows nothing. Look at how hover works for user
functions (`compiler/src/lsp*`, `compiler/tests/lsp.rs`).

## Do

- Hover on a built-in shows its signature(s) as Ouro code — both forms for
  `min`/`max` and `range` — plus a one-line description. Hover on a `Date`
  field shows `year: int` etc. with a one-liner (`weekday`: "Monday = 0 …
  Sunday = 6").
- Keep the one-liners consistent with `docs/guide.md` §4 (don't parse the
  guide at runtime; a table in the compiler is fine). Add a test that
  every `Builtin::ALL` entry has hover text, so a new built-in without it
  fails.
- LSP tests: hover on a few built-ins at a call site and as a bare name,
  and on `d.weekday`.

Respect the machine limits. Before `IMPLEMENTER DONE`: `git merge mvp`,
suite green, `git status` clean, every file in your Result committed.

Done when the tests pass and the standard "Done means" holds.

## Result

Hover now works on every built-in and on `Date` fields.

- `compiler/src/lsp/builtins.rs` (new): a table of signatures plus a one-line description for each `Builtin`, and `Date` field one-liners. The unit test `every_builtin_has_hover_text` loops over `Builtin::ALL`, so a new built-in without an entry fails to compile (the match is exhaustive) or fails the test.
- `compiler/src/lsp/nav.rs`: `Res::Builtin` hovers with the table text. A `Date` access gets a name-span at the tail of `d.weekday`.
- Hover text may now have a blank line followed by a plain-text description. Both hover formatters (`analysis.rs`, `project.rs`) go through `builtins::markdown`, which puts the code in the ```ouro block and the description after it.
- Tests: `builtins_and_date_fields_hover` in `compiler/tests/lsp.rs` covers `len` at a call site, `min` as a bare name, `max`, `checked_pow` and `d.weekday`/`d.year`. I updated the two existing tests that expected a built-in to hover as nothing.

Judgment calls: `Date` hovers with its `Date.of` signature. `min`/`max`/`range`/`len`/`sum` show every form, one per line.

Suite, clippy and fmt are clean. `git merge mvp` was already up to date.
