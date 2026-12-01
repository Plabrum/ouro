# 038: Half-typed `case` pattern cascades in the editor

Read `control/IMPLEMENTER.md`, `control/tasks/025-recovery-cascades.md`
(how earlier editor cascades were fixed: the recovery approach and the
dogfood harness) and the Notes for controller in
`control/tasks/037-checked-and-diagnostics.md`.

## The bug

While typing a `match` arm, a damaged pattern such as `case Bin(op, l` or
`case Symbol(` loses the names that pattern would bind, so every use of
them in the arm body reports "unknown name". 037 had to raise the dogfood
budgets for `examples/parse/evaluator.ouro` (11 cascades) and
`parser.ouro` (13) because of it; every other example is at 0.

## Do

- Fix it at the right layer (parser recovery keeping the partial pattern's
  bindings, or the checker not reporting unknown names that a damaged
  pattern in the enclosing arm would plausibly bind — pick whichever is
  smaller and principled, and explain in the Result). There must still be
  exactly one error, at the damaged pattern.
- A `fail` fixture (or LSP test) per shape: unclosed `(`, missing a
  payload name, trailing comma, a nested constructor cut off.
- Bring the `parse` budgets in `editors/nvim/test/dogfood_budget.json` back
  to `cascades: 0` and lower `max_diagnostics` to what you measure. If any
  other example's budget can drop now, drop it.

Respect the machine limits. Before finishing, `git merge mvp` and get the
suite green.

Done when every example's dogfood budget has `cascades: 0` and the standard
"Done means" holds.

## Result

Fixed in the resolver (names) plus one lexer rule; every example's dogfood budget is now `cascades: 0`.

- **Names (resolver):** the guard and body of a `case` arm whose pattern failed to parse no longer report "unknown name". The damaged pattern would have bound those names, and the parser can't say which ones (a cut at `case Symbol(` has none to keep). I chose this over keeping the partial pattern's bindings in the parser because that doesn't cover cuts before any name is typed, and it reuses the "unknown stays quiet" idea from 025/029. The same rule covers the body of an `if` whose condition failed to parse (`if token_of(b` swallows the `exponent = ... except err:` lines below it, which gave the other `parser.ouro` cascades). The syntax error is still reported once. Cost: a real unknown name inside a damaged arm shows up only after the pattern is fixed.
- **Lexer:** inside an unclosed bracket, a line that starts with `if`, `for` or `else` and ends in `:` is now a statement header, not a continuation of the bracket (`a if c else b` never ends in `:`). Before, `case Symbol(t` followed by `if text == "(":` merged the two lines and produced two extra parser errors.
- **Fixtures** (`tests/fixtures/fail/`, each exactly one error): `cascade_case_unclosed_paren`, `cascade_case_missing_payload_name`, `cascade_case_trailing_comma`, `cascade_case_nested_cut`, `cascade_case_cut_before_if`, `cascade_header_if_cut`. The first four plus the `if` one cascaded into 3–4 extra "unknown name" errors before; the shapes use `except err:` lines as in the evaluator.
- **Budgets** (`editors/nvim/test/dogfood_budget.json`): `parse/evaluator` 11 cascades / 7 diagnostics → 0 / 4, `parse/parser` 13 / 10 → 0 / 3, `grades/main` max diagnostics 6 → 5. All other examples were already 0.
- **See it:** `cargo test --test fixtures`, `cargo test --test editors typing`.
