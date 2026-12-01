# 033: Small red team (`strip`) + cross-module editor checks

Read `control/IMPLEMENTER.md` and the Result tables of
`control/tasks/023-redteam-v1.md` and `031-redteam-final.md` so you don't
repeat attacks. Keep this task short (aim for under an hour).

## Part 1: `strip` (task 030)

Attack `strip` vs Python's `str.strip()` on edge inputs: empty, all
whitespace, unicode whitespace (U+00A0, U+2003, U+3000, U+0085, U+FEFF),
tabs/CR/LF/VT/FF, combining characters, long strings. Also combined with
`split`, `join`, `chars`, `len`, `parse_int`, format specs. Any mismatch is a
hole: fixture `rt_3NN_slug` + fix. Where Python's and the docs' definitions
of whitespace might differ, the docs win; if the docs are silent, record it
under Notes for controller rather than choosing.

## Part 2: language server across modules

Using the existing scripted headless-nvim / LSP test harness
(`compiler/tests/lsp.rs`, `compiler/tests/editors.rs`), check on
`examples/ledger` and `examples/orders` (multi-module):

- go-to-definition on an imported function, type, constructor and record
  field jumps to the right file, line and column in the other module;
- hover on an imported name shows its type/signature;
- after an edit that breaks the imported module (e.g. renaming an exported
  function), the importing file's diagnostics are sensible (one error at
  the use, no cascade), and they clear once fixed.

Each bug → fix + a test in `compiler/tests/lsp.rs`. Each check that holds →
a regression test there too (keep them fast).

Respect the machine limits (`timeout`, memory caps, `CARGO_BUILD_JOBS=2`).
Before finishing, `git merge mvp` and get the suite green.

Done when a table of attacks/checks is in your Result and the standard
"Done means" holds.

## Result

No holes found in either part. Everything held, so the only changes are
regression tests. `git merge mvp` done (picked up task 032); `cargo test`,
clippy, `fmt --check` and all examples are green.

### What changed

- `tests/fixtures/pass/rt_301_strip_edges` (+ `.stdout`): `strip` edge cases
  plus combined use with `split`, `join`, `chars`, `len`, `in`, `parse_int`
  and format specs.
- `compiler/tests/lsp.rs`: four new tests (about 0.3 s each), running over
  scratch copies of `examples/orders` and `examples/ledger`.

### How to see it

`cargo test --test fixtures rt_301` and `cargo test -p ouro --test lsp`.

### Part 1: attacks on `strip`

| # | Attack | Outcome | Fixture |
|---|---|---|---|
| 1 | About 900 generated inputs (3 seeds × 300, plus fixed cases) against a Python model of `str.strip()` (U+001C..U+001F excluded, per JC-013): empty, all whitespace, NBSP, U+2003, U+3000, U+0085, U+FEFF, U+2028/2029, U+1680, U+2000..200A, U+202F, U+205F, tab/CR/LF/VT/FF, NUL, ZWSP, U+180E, combining marks (alone and after whitespace), emoji, digits and signs. Output through `len`, `chars`+`join`, `split`, `in`, `f"{r:>4}\|{len:03}"`, idempotence, and `strip(r + "x")`. | Identical to Python on every case. | `rt_301` (subset, seed 7) |
| 2 | 1000- and 5000-character strings with one outer space | Correct. | `rt_301` |
| 3 | U+001C/U+001F, U+200B, U+FEFF (not stripped by Ouro per JC-013; U+FEFF and ZWSP aren't whitespace in Python either) | Kept, as documented. | `rt_301` |
| 4 | `parse_int(strip(...))` on padded, NBSP/U+3000 padded, inner-space, blank, and BOM-prefixed numbers | `42`, `-7`, `None`, `None`, `None`, as expected. | `rt_301` |
| 5 | `strip` of `split` pieces, `split` of a stripped string | Correct. | `rt_301` |

### Part 2: language server across modules

| # | Check | Outcome |
|---|---|---|
| 1 | orders: definition on an imported function (in the import list and at the call), type annotation, record constructor, keyword argument (field), enum variant, newtype constructor | Right file, line and column in all cases. |
| 2 | orders: hover on the same | Signature or type shown (`def price(...) -> Quote`, `record Order`, `lines: list[Line]`, `OrderState.Draft`, `newtype OrderId = int`). |
| 3 | ledger: definition and hover on imported `balance`, `Ledger`, the variant `SUPPLIES_EXPENSE`, and the field `entry` of an imported record read through a value | Correct. |
| 4 | Rename an exported function in the open imported module (orders `price`, ledger `balance`, which is used many times) | Exactly one error in the importer, at the import name ("module `pricing` has no name `price`"); no cascade at the uses. It clears when the rename is undone. |
| 5 | Syntax error in the open imported module | One error, reported in the broken file; the importer gets no extra error. Clears when fixed. |

### Judgment calls

- Tests work on copies of the examples in a scratch directory (so edits never
  touch the repo). Because the server re-publishes the importer's diagnostics
  when another file is opened or changed, the new tests skip stale publishes
  with a small `diagnostics_where` helper instead of taking the next one.
- The headless-nvim harness (`editors.rs`) wasn't needed: the checks are
  protocol-level and live with the other LSP tests.

## Notes for controller

- None.
