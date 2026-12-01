# 039: Red team — features since round 031

Read `control/IMPLEMENTER.md` and the Result tables of
`control/tasks/031-redteam-final.md` and `033-redteam-strip-editor.md` so
you don't repeat attacks. Keep it short (aim for under an hour). Attack
what landed since:

- **`.Nf` precision** (034, JC-017): differential vs `python3` on values
  the 034 fixture doesn't cover (random doubles over the whole exponent
  range, subnormals, values just either side of a rounding tie, `.0f` on
  `x.5`, `.100f`), combined with width/alignment; any trap or mismatch is
  a hole.
- **`str * int`** (034, JC-018): huge counts, `MIN`/`MAX`, negative,
  inside f-strings, chained (`"ab" * 3 * 2`), precedence with `+`, empty
  strings, multi-byte characters + `len`. Only the out-of-memory failure is
  allowed.
- **`checked_mod` / `checked_pow`** (037): random pairs vs a `python3`
  model including the overflow boundary.
- **One-error-for-unhandled-optional** (037): after the first report the
  checker treats the binding as non-optional for the rest of the compile.
  Prove it can never let a program **build**: try every way to get an
  `int | None` binding used as `int` where the first error is suppressed,
  hidden behind another error, or in a different function/module, and
  confirm `ouro check`/`run` always fail. Also check that real, unrelated
  errors later in the same function are still reported.

Every hole → fixture `rt_4NN_slug` + fix (or `known/` + reason). Respect the
machine limits (`timeout`, memory caps). Before finishing, `git merge mvp`
and get the suite green.

Done when a table of attacks is in your Result and the standard "Done
means" holds.

## Result

No holes found; everything held. Only regression fixtures were added. `git
merge mvp` was a no-op. `cargo test`, clippy and `fmt --check` are green
(`examples/` run as part of `cargo test`).

### What changed

- `pass/rt_401_float_precision_diff`, `pass/rt_402_checked_mod_pow_diff`
  (both `.stdout` from python3 / a python model), `pass/rt_403_str_repeat_edges`,
  `fail/rt_404_unhandled_optional_once` (+ `.stderr`).

### Attacks

| # | Attack | Outcome | Fixture |
|---|---|---|---|
| 1 | `.Nf` vs python3: 3 seeds × ~160 values (random bit-pattern doubles over the whole exponent range, subnormals, dyadic ties, `nextafter` either side of ties, `x.5`, 2^52-ish) × 11 specs (`.0f .1f .2f .5f .17f .30f .100f`, `>14.3f`, `<14.3f`, `>3.0f`, `>1.1f`) | Byte-identical, no traps. | `rt_401` (seed 11) |
| 2 | `str * int`: `MIN`/`MAX` counts, `"" * MAX`, negative, `0`, chained (`"ab" * 2 * 2`, `2 * 3 * "x"`), with `+` both sides, parenthesised count, in f-strings with width/alignment, `==`, multi-byte + `len`, 2M-char result | Correct. `"ab" * 2^62` and `* 3e9` under a 4 GB cap: `runtime error: out of memory`, clean exit. | `rt_403` |
| 3 | `checked_mod`/`checked_pow` vs python model: 3 seeds × 300 pairs, incl. `MIN`/`MAX`, `b = 0`, `-1`, `MIN % -1`, bases `±2, ±3, ±10, 3037000500` with exponents 0..65 at the overflow edge, negative exponents | Identical. | `rt_402` (seed 11) |
| 4 | Unhandled optional: first use as arg, `+`, unary, `f"{}"`, comparison, annotation, return, list element, comprehension, lambda, `match`, `max`, rebinding copy; tuple destructuring; record field; optional parameter; top-level `v = f(1)` used in two functions and from another module; two functions each with their own binding | Every program fails `ouro check` and `run`. The suppression is per `LocalId` and only for plain `x = e` locals, so other functions, modules, top-level values, copies (`y = x`), fields and parameters each report. | `rt_404` |
| 5 | Real later errors after the first one in the same function (`z: int = "s"`, `1 + "a"`, `y: str = x`) | Still reported. | `rt_404` |

### Notes for controller

- Cosmetic: after the first report the binding is treated as `int`, so a
  later `if x is None:` in the same function gives "`x` is `int`, so it can
  never be None" (a follow-on error). Not a hole (the compile fails anyway).
- `docs/build-log.md` mentions `pass/checked_mod_pow`, which doesn't exist;
  the `checked_*` coverage is in `checked_arithmetic`/`checked_ops` and now
  `rt_402`.
- Fixtures in `pass/` must be `ouro fmt`-clean (a CLI test runs `fmt --check`
  over them); generated fixtures need formatting first.
