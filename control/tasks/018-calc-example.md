# 018: `examples/calc`: an expression evaluator

Write it **as a real user would**, starting from the problem. Read
`docs/design.md` and `docs/decisions.md` so you know what Ouro intends,
then write the program you'd want to write.

## The program

`examples/calc/`: evaluate arithmetic expressions with variables.
- A **recursive enum** for the syntax tree (numbers, variables, binary
  operators, unary minus, `let name = e1 in e2` style binding if you like).
- `eval(expr, env) -> Result[int, EvalError]` where `EvalError` is an enum
  (unknown variable, division by zero, overflow via `checked_*`). Errors
  propagate with `except`.
- **Deep recursion that relies on tail calls**: e.g. evaluate a sum
  expression of depth 100,000 built by a tail-recursive builder, or count
  down a very long chain — something that would overflow without tail calls.
- `match` exhaustiveness on the operator enum.
- Build the trees in code (a tokenizer/parser from strings is welcome if
  Ouro's string support allows it; if it doesn't, that's a request).
- Print each expression (a `show(expr) -> str` function) and its result or
  error.

## Language requests

Whenever Ouro can't do something you naturally wanted, or makes it awkward,
file `control/requests/NNN-slug.md` (next free number) with: the code you
wanted to write, what you wrote instead, which example hit it, and a
suggested tier (A: already in the docs; B: small, unspecified, one obvious
answer; C: changes direction). Then work around it. Also file compiler bugs
(wrong output, bad or cascading diagnostics, crashes, bad editor behaviour)
as tier "bug" with a minimal repro. Do **not** change the compiler yourself.

## Done when

- `cargo test` runs the example through the examples harness and it passes
  (`ouro run` output, no warnings, `fmt --check`, tree-sitter parity).
- `README.md`: what it does, the one command to run it, which language parts
  it exercises, and what was awkward (honestly).
- `expected.stdout` verified independently (e.g. an uncommitted Python
  script); say how in your Result.
- Requests filed for every awkward spot and bug.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

Added `examples/calc/` (`main.ouro`, `expected.stdout`, `README.md`): a recursive-enum expression evaluator with `let`, `Result`/`except` error propagation, `checked_*` overflow, exhaustive `match` on `Op`, and a 100,000-deep `let` chain that relies on tail calls. See it with `ouro run examples/calc/main.ouro`; `cargo test`, clippy and `fmt --check` are clean, and the examples harness (run, check, fmt, tree-sitter) passes.

`expected.stdout` was verified independently with an uncommitted Python script that re-implements the evaluator (64-bit range checks, floor division) and printed identical output (`diff` clean).

Requests filed: 020 (no string indexing/slicing/split, so no parser), 021 (None to Result conversion), 022 (qualified constructors are noisy), 023 (local named `sum` rejected as a built-in). No compiler bugs found.

Judgment calls: division is floor division; no parser, so trees are built in code; the left-nested sum is 10,000 deep (100,000 also ran by hand).
