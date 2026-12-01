# 053: Cross-module editor checks on `parse` and `payroll`

Read `control/IMPLEMENTER.md` and the Result of
`control/tasks/033-redteam-strip-editor.md` (Part 2: the cross-module LSP
checks on `orders`/`ledger` and the `diagnostics_where` helper in
`compiler/tests/lsp.rs`). Repeat them on the two newer multi-module
examples, `examples/parse` (5 modules) and `examples/payroll` (5 modules).
Small task.

- Go-to-definition and hover on: an imported function, an imported type,
  an enum variant used in a `match` (`Token.Symbol`, a `DeductionRule`
  implementation), a record field read through an imported value, a
  newtype (`Cents`), a contract implementation and the catalog builder;
  plus hover on a built-in and on `d.weekday` inside those files.
- Rename an exported function in the imported module → exactly one error
  in the importer at the import; clears when undone. A syntax error in the
  imported module → one error, in that file only.
- Each check → a fast regression test in `compiler/tests/lsp.rs` (reuse
  the 033 helpers; scratch copies of the examples). Each bug → fix + test.

Before `IMPLEMENTER DONE`: `git merge mvp`, suite green, `git status`
clean, every file in your Result committed.

Done when a table of checks → result is in your Result and the standard
"Done means" holds.

## Result

No bugs found. Only change: four regression tests in `compiler/tests/lsp.rs`
(scratch copies of the examples, reusing the 033 helpers; the file's whole
suite runs in about 48 s, the four new tests are each well under a second).

### Checks

| # | Check | Result |
|---|---|---|
| 1 | parse: definition on imported functions (`evaluate` in import list and call, `tokenize`, `parse_line`, `show`); hover on `evaluate` | Right file/line/column; signature shown |
| 2 | parse: imported types `Env`, `Failure`; variant `Env.Bind(` | Correct; hover `record Failure` |
| 3 | parse: enum variant in a `match` (`case Let(name, ...)` in main; `Token.Symbol(")")` and `case Symbol(text)` in parser) | Jump to the variant in `syntax.ouro`; hover `Stmt.Let`, `Token.Symbol` |
| 4 | parse: record field through an imported value (`failure.col`) | Jumps to `Failure.col`; hover `col: int` |
| 5 | parse: hover on built-in `chars` | Signature shown |
| 6 | parse: rename `tokenize` in open lexer | One error in `main` at the import; clears on undo |
| 7 | parse: syntax error in lexer | One error, in lexer only; clears on fix |
| 8 | payroll: `build_catalog` (import and call), `dollars`, `DeductionCatalog`, newtype `Cents` (def + hover `newtype Cents = int`) | Correct |
| 9 | payroll: modules `Pension` (import and use in the catalog list) | Jump to `module Pension` in `rules.ouro` |
| 10 | payroll: contract `DeductionRule` (in `implements` clauses of rules.ouro), `round_div`, `Cents` in rules | Correct |
| 11 | payroll: field read through an imported value (`emp.pay`, `Employee.pay`) | Correct; hover `pay: Pay` |
| 12 | payroll: hover on built-in `min` (rules) and `d.weekday` (model) | `min(a: T, b: T) -> T`; `weekday: int` with Monday = 0 |
| 13 | payroll: rename `build_catalog` in open deductions | One error in `main` at the import; clears on undo |
| 14 | payroll: syntax error in deductions | One error, in that file only; clears on fix |

### Judgment calls

- A `match` on a contract implementation isn't a language construct, so
  "a `DeductionRule` implementation" is covered by the `implements` clauses
  and the `Pension` module import.

## Notes for controller

- None.
