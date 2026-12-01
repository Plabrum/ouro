# 044: `d.weekday` (JC-021) and two-argument `min`/`max` (JC-022)

Read `control/IMPLEMENTER.md`, then **JC-021 and JC-022 in
`docs/judgment-calls.md`** — exact shapes, test points and error wording.
Follow them exactly; if something is ambiguous, note it for the controller
and pick the reading closest to Python. Follow how `.year` on `Date` and
the list form of `min`/`max` are built (grep the checker, codegen and
runtime).

## Do

1. `d.weekday` (JC-021): checker, codegen, runtime; the updated `Date`
   field note. A `pass` fixture with JC-021's test points plus ≥ 200 dates
   (pre-1970, leap days, year 1 and 9999 if `Date` allows them) whose
   `.stdout` comes from `python3`'s `datetime.date.weekday()`.
2. `min(a, b)` / `max(a, b)` (JC-022) alongside the list form, with its
   NaN rule and errors. `pass` fixture vs `python3` (including `nan`,
   `-0.0` vs `0.0`, `str`), `fail` fixtures for the listed errors.
3. Editor layers: hover/LSP and tree-sitter highlights know the new
   names/forms (grep how `checked_mod` was added in task 037).
4. `examples/payroll`: use `.weekday` (drop the hand-written `weekday`)
   and `min`/`max` (drop the three `x if x < c else c`). `expected.stdout`
   must not change; update the README's "awkward" section.
5. `docs/guide.md`, if it exists on `mvp` when you `git merge mvp` (task
   043 writes it): document both in the built-in reference; its tests must
   pass.

Respect the machine limits. Before `IMPLEMENTER DONE`: `git merge mvp`,
suite green, `git status` clean, every file in your Result committed.

Done when the above tests exist and pass and the standard "Done means"
holds.

## Result

Built JC-021 and JC-022.

- `d.weekday` (Monday = 0): `DatePart::Weekday` in the checker, codegen and
  `Date::weekday()` in the runtime (floored remainder, so pre-1970 is right).
  The field error now reads ``a `Date` has `.year`, `.month`, `.day` and
  `.weekday` ``; calling it (`d.weekday()`) adds the note ``weekday is a
  field, like year: write d.weekday``.
- `min(a, b)` / `max(a, b)`: `min_max_pair` in the checker (returns `T`),
  `ouro_rt::min2` / `max2` (`b if b < a else a`, so NaN follows Python).
  0 or 3+ arguments give "takes one list or two values" (3+ with the list
  note); keyword arguments, `Optional` values, non-`int/float/str` and
  mismatched types are reported.
- Fixtures: `pass/date_weekday` (260 dates incl. 0001-01-01, 9999-12-31,
  pre-1970, leap days; stdout from Python's `date.weekday()`),
  `pass/min_max_pair` (nan, inf, `-0.0`, `str`; stdout from Python),
  `fail/min_max_pair_misuse`, `fail/date_weekday_call`.
  `fail/list_builtins_misuse.stderr` lost its `max(3, 4)` error (now valid).
- Highlights: `min` and `max` added to the builtin list. The LSP has no
  hover text for builtins or `Date` fields, so nothing changed there.
- `examples/payroll`: `.weekday` replaces the hand-written `weekday`
  (`is_workday` checks the `Date.of` optional); `min` replaces the three
  conditionals. `expected.stdout` unchanged; README updated.
- `docs/guide.md` (landed from 043): `Date`, `max`, `min` entries and the
  Python-differences row updated, with tested examples.

## Notes for controller

- Payroll's old `weekday` was 0 = Sunday; `is_workday` was adapted to Python's
  numbering (`< 5`).
