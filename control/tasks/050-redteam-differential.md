# 050: Red team — differential vs python3, everything built so far

Read `control/IMPLEMENTER.md` and the Result tables of the previous red
teams (`control/tasks/{009,023,031,033,039}-*.md`) for the generator
approaches already used; reuse their generator if one is in the tree or in
a Result. Keep it to about an hour.

Write a random-program generator over the **shared subset of Ouro and
Python** as it stands now: ints with `checked_*` and the overflow
boundary, floats with `.Nf`/width/alignment specs, strings with `split`,
`join`, `strip`, `chars`, `len`, `str * int`, `in`, slicing-free indexing
(as `except`-guarded lookups that the Python side models), comprehensions
with filters, `min`/`max` (both forms), `sum`, `range`, tuples, records
(Python side: plain classes or tuples), enums + `match` (Python side:
`match` statements on tagged tuples), `Date` with `.weekday`, tail-recursive
functions. Generate ≥ 500 programs over several seeds, run both, compare
stdout byte for byte. Every mismatch, ICE, rustc rejection or trap outside
the allowed set is a hole: fixture `rt_5NN_slug` + fix (or `known/` +
reason). Keep a regression fixture of a held sample (one seed).

Respect the machine limits (`timeout`, memory caps, `CARGO_BUILD_JOBS=2`;
batch programs into one file per run where possible so you don't compile
500 binaries). Before `IMPLEMENTER DONE`: `git merge mvp`, suite green,
`git status` clean, every file in your Result committed.

Done when a table of feature areas → programs → result is in your Result
and the standard "Done means" holds.

## Result

### What changed

No holes found; everything held. Added the generator and a regression fixture.

- `tests/redteam/gen_differential.py SEED OUTDIR [BATCHES] [PER_BATCH]`: writes
  paired `bNN.ouro` / `bNN.py` batch files (one build per batch).
- `tests/redteam/run_differential.sh SEED [BATCHES] [PER_BATCH]`: generate, run
  both, compare stdout byte for byte, report mismatches.
- `pass/rt_501_differential_sample` (+ `.stdout` from python3): 40 programs, seed 11.

How to see it: `tests/redteam/run_differential.sh 3 10 10` (needs `target/debug/ouro`).

### Results

Seeds 1 to 7 (seed 1: 40 programs, seeds 2 to 7: 100 each) = 640 programs,
plus the 40-program fixture sample (seed 11). Zero mismatches, ICEs, rustc
rejections or unexpected traps.

| Feature area | Programs | Covers | Result |
|---|---|---|---|
| int_arith | 49 | random trees of `+ - * // %`, unary `-`, 2-arg `min`/`max`, conditional exprs, `and`/`or`/`not`; `{:>9}`, `{:<7}`, `{:,}`, `{:08}` | identical |
| checked | 48 | all six `checked_*` with boundary values (MIN, MAX, ±3037000500, 2^32, 2^62), `b` in {0, ±1, 62..65}; chained `except` | identical |
| float_fmt | 76 | `.0f .1f .2f .3f .6f .15f`, `>12.2f`, `<12.3f`, `>3.0f`, `>20.1f` on values up to 1e30, ties, ±0.0; float `min`/`max` | identical |
| float_print | 63 | plain `print`/`str` of floats incl. exponents (`1.2e+17`, `-6.4e+20`) | identical |
| strings | 57 | `split`/`join`/`strip`/`chars`/`len`, `str * n` (n from -1), `in`, multi-char/non-ASCII separators, tab, é, 日, width/align, `except`-guarded index | identical |
| lists | 65 | comprehensions with filters and several `for`s, `sum`, `range` 1/2-arg, list and 2-arg `min`/`max` (int, str, float), `except` index incl. negative/out of range, `in`, `+` | identical |
| tuples | 62 | tuple `match` with guards, literal patterns, destructuring, `==` | identical |
| records | 53 | construction, field access, `replace`, comprehensions over records | identical |
| enums | 63 | `match` on 4-variant enum, guards, or-patterns, generated exhaustive arm sets vs tagged-tuple `match` | identical |
| dates | 47 | `Date.of` valid and invalid (month 0/13, day 0/32, Feb 29 on non-leap), `.weekday/.year/.month/.day`, ordering, print | identical |
| recursion | 57 | tail-recursive `gcd`, `digsum`, `collatz`, a 3M-step loop, `fibmod` with 200k steps | identical (no stack growth) |

Trap paths (12 hand-written one-line programs, exit code and message checked):
`+ - * **` overflow, unary `-MIN`, `MIN // -1`, `sum` overflow, `//` and `%` by
zero, negative exponent: all exit 101 with the documented message and a
correct line:column. (`MIN % -1` gives 0, as in Python.)

### Judgment calls

- Plain int arithmetic is kept far from i64 bounds; overflow behaviour is
  tested through `checked_*` (model in the Python prelude) and the trap list above.
- Tuples have no `<` in Ouro (documented), so only `==`/`!=` is compared.
- The `.stdout` for the fixture is python3's output, not Ouro's.

## Notes for controller

- Stderr of `ouro run` on generated batches is full of "never called" warnings
  (unused helper functions); expected for the shared prelude, not a bug.
