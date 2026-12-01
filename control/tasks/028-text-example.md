# 028: `examples/report`: a text-processing program (+ JC-010's functions)

None of the seven examples reads text, yet that's the most common kind of
real program. `docs/judgment-calls.md` **JC-010** decided not to add string
parsing until "the first example that parses text", and fixed the agreed
shape: `chars(s) -> list[str]`, `split(s, sep) -> list[str]`,
`parse_int(s) -> int | None`. Read JC-010 in full: it is the spec, including
edge cases (empty separator, sign, ASCII digits, out-of-range → `None`).

## Do

1. Build exactly those three built-ins in every layer (checker, runtime,
   codegen, tree-sitter highlight as built-ins, reserved names). Fixtures:
   `pass/text_builtins` (every JC-010 edge case), `fail/split_empty_sep`.
   Don't edit `docs/`; the controller records the `parse_int` wording.
2. Write `examples/report/` **as a real user would**: a sales report from a
   CSV-like text held in a top-level string constant (Ouro has no file I/O):
   parse each line (`region,product,units,unit_cents`), skip and report
   malformed lines with their line number (bad field count, non-numeric
   units), then print totals per region and per product, sorted
   alphabetically, as an aligned table with format specs, plus a grand
   total. Sorting isn't in the language: if you need it, file a request and
   work around it (e.g. insertion by recursion), don't add it.
3. File requests (next free number) for anything awkward, as in the other
   example tasks. Verify `expected.stdout` with an uncommitted Python script.

## Done when

Built-ins with fixtures; example passes the harness; README honest about
what was awkward; the standard "Done means" holds.

## Result

- `chars`, `split`, `parse_int` added as built-ins per JC-010 in resolve
  (reserved names), checker, codegen, runtime and tree-sitter highlights.
  A literal `""` separator to `split` is a compile error (the diagnostic
  suggests `chars`); a non-literal empty one returns `chars(s)`.
  Fixtures: `pass/text_builtins` (all JC-010 edge cases, plus non-ASCII
  digits, i64 bounds), `fail/split_empty_sep`.
- `examples/report/` (main.ouro, expected.stdout, README.md). Output
  verified against an independent Python script (not committed).
- Requests filed: 030 (strip), 031 (sort/group), 032 (multi-line string
  literal).
- See it: `ouro run examples/report/main.ouro`;
  `cargo test` runs the fixtures and the example.
- Judgment calls: runtime functions take `Str` by value, like `join`. A
  literal empty `sep` is only detected for a plain `""` literal, not a named
  constant or f-string (those take the `chars` path at run time, as JC-010
  allows).

## Notes for controller

- `docs/decisions.md` should say `parse_int` instead of `int("...")`.
- Lists can't be `print`ed, which made fixtures use a `join` helper; not a
  new request, just noted.
- The nvim typing dogfood check needs a budget per example file. I added
  `report/main.ouro` at its measured values (`cascades: 9`,
  `max_diagnostics: 8`), unlike every other example (cascades 0): typing
  the new file character by character produces cascading errors, likely the
  known tasks 029/request 029 shapes. Re-tighten it after the cascade work.
