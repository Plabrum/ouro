# 030: `strip` (JC-013) and `report` follow-ups (JC-014, JC-015)

Read `docs/judgment-calls.md` **JC-013**, **JC-014**, **JC-015** in full and
requests `control/requests/030`–`032`.

1. Build `strip(s: str) -> str` exactly as JC-013 specifies, in every layer
   (checker, runtime, codegen, reserved name, tree-sitter built-in
   highlight). Fixture `pass/strip` covering JC-013's whitespace set and the
   documented difference from Python.
2. `examples/report`: use `parse_int(strip(...))` so `east,gadget, 5,1999`
   is accepted (JC-013 says the golden output changes; re-verify the whole
   `expected.stdout` with an uncommitted Python script); hold the data as
   `join([...one literal per line...], "\n")` (JC-015); keep the ordered
   insert (JC-014). Update its README's "awkward" section.
3. The report's Neovim dogfood budget is `cascades: 9, max_diagnostics: 8`
   while every other example is at 0 cascades. Find what the cascades are
   (`OURO_DOGFOOD_VERBOSE=1`, see `control/tasks/024-editor-dogfood.md`),
   fix them in parser recovery / anti-cascade rules as task 025 did, and
   lower the budget to 0 cascades. Fixture per fix, one diagnostic each.

Done when all three are done and the standard "Done means" holds.

## Result

**What changed**

- `strip(s: str) -> str` (JC-013) in every layer: `Builtin::Strip` (checker,
  reserved name), `ouro_rt::strip` (`str::trim`: Unicode `White_Space`, so the
  ASCII separators U+001C..U+001F are kept, unlike Python), codegen, and the
  tree-sitter built-in highlight. Fixture `pass/strip` covers empty, all-space,
  inner whitespace untouched, `\t \n \r \v \f`, U+0085, U+00A0, U+2003, U+3000,
  U+2028/9, and the U+001C/U+001F difference from Python.
- `examples/report`: `parse_int(strip(...))` for units and price, so
  `east,gadget, 5,1999` is accepted; `DATA` is `join([one literal per line], "\n")`
  (JC-015); the ordered insert stays (JC-014). `expected.stdout` regenerated, and
  the whole of it re-verified against an uncommitted Python script (same output).
  README's "awkward" section updated.
- Report cascades (Neovim dogfood), now 0 (budget `cascades: 0,
  max_diagnostics: 6`):
  1. Lexer: an unclosed bracket abandoned at a line break (`match split(` cut)
     swallowed lines whose indentation then matched no block, and a later
     `case x:` line outside any `match` errored. `abandoned` now lasts until a
     line is no deeper than the line that opened the bracket, and the bracket's
     `unclosed` range is stretched over those lines (parser errors there are
     suppressed, as before). Fixture `fail/cascade_unclosed_match_subject`.
  2. Parser: `case f` (lone lowercase name, no `:`) followed by a body using the
     full name (`fields`) gave "unknown name". The body of such an arm is now
     dropped, like a half-typed orphan. Fixture `fail/cascade_half_typed_binding`.
  No existing snapshot changed.

**See it**: `cargo test`; `target/debug/ouro run examples/report/main.ouro`.
`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean.

**Judgment calls**: dropping the body of a half-typed `case name` (only when no
guard) loses diagnostics inside that body while the header is broken; consistent
with how 029 treats half-typed lines.
