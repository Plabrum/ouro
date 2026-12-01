# 032: `examples/grades` — a gradebook

Write a new example app the way a real user would: start from the problem,
not from the features you know work. Read `control/IMPLEMENTER.md`, then
skim `examples/report/` (layout, README style, how the harness finds
examples) and the "Decided overnight" section of `docs/decisions.md` plus
`docs/judgment-calls.md` so you know what exists and what was deliberately
left out.

## The program

A course gradebook. Student data is embedded in the program as text lines
(no file I/O), e.g. `"ada,92,88,95"`, plus a few malformed lines
(missing scores, a non-number, an out-of-range score) that must be
reported, not crash. The program prints:

1. a per-student table: name, average (one decimal place), letter grade
   (A ≥ 90, B ≥ 80, C ≥ 70, D ≥ 60, else F), aligned with format specs;
2. the malformed lines with a one-line reason each;
3. class statistics: count, mean, highest and lowest average (with names);
4. a letter-grade histogram (`A | ####  4`);
5. the students **ranked by average**, highest first (ties: by name).

Use records for students, an enum for the parse error, `Result`/`except`
for parsing. Keep it under ~200 lines; split into modules only if that is
what you'd naturally do.

## Rules

- **Don't add language features.** If something is awkward or missing
  (ranking is the likely one: see JC-014), write the workaround a user would
  write AND file `control/requests/033-<slug>.md` with: the code you wanted
  to write, what you wrote instead, line counts, and that `grades` hit it.
  Leave tiering to the controller.
- Compute `expected.stdout` independently with a short `python3` script over
  the same data (don't commit the script; paste it into your Result) and
  confirm `ouro run` matches byte for byte.
- The example must pass the examples harness: `ouro run` vs
  `expected.stdout`, no warnings, `ouro fmt --check`, tree-sitter parse.
- Add a `README.md`: what it does, which language parts it exercises, and
  what was awkward.
- Add `grades` to the examples table in `docs/build-log.md` §2 only if that
  table is the harness's source; otherwise leave the build log to the
  controller.

Done when the examples test passes with `grades` included and the standard
"Done means" holds.

## Result

`examples/grades/` (`main.ouro`, 214 lines; `expected.stdout`; `README.md`).
Run: `ouro run examples/grades/main.ouro`. `cargo test`, clippy and fmt are
clean, including the examples harness (`ouro run` vs `expected.stdout`,
`fmt --check`, tree-sitter parse).

**Workarounds** (each filed as a request, none added to the language):
- `control/requests/033-grades-ranking.md`: hand-written insertion sort (~22 lines).
- `034-float-format-precision.md`: `{x:.1f}` is rejected, so averages are
  integer totals formatted by `tenths` (letter grades computed from the total).
- `035-string-repeat.md`: `"#" * n` is rejected; recursive `hashes`.
- Also awkward: `ranked[0]` is `T | None`, no `?` operator (used `except e: return Err(e)`).

**Judgment calls:** exactly 3 scores per line (a 4th or a missing score is a
`WrongFieldCount`); "lowest" is the last in the ranking (ties by name); the
mean is rounded half up (no tie occurs in this data). I added
`grades/main.ouro` to `editors/nvim/test/dogfood_budget.json`, which the
editor dogfood test requires for every example (same budget as `report`).
Build log §2 not touched (the harness scans the directory).

**Expected output script** (not committed; `Fraction` for exact rounding):

```python
DATA = [...same 15 lines...]
def r1(fr): t=(fr*10+Fraction(1,2)).__floor__(); return f"{t//10}.{t%10}"
# parse: split(","), len!=4 -> field-count error; int() failure -> not a
# whole number; any score outside 0..100 -> out of range
# letter from Fraction(total,3) >= 90/80/70/60; rank = sorted(key=(-total,name))
# rows: f"{n:<8}{avg:>8}  {L}", f"{L} | {'#'*n:<6}{n:>2}", f"{i:>2}. {n:<8}{avg:>6}"
```

`ouro run` output matches the script's output byte for byte (`cmp`).
