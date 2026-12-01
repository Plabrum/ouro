# 017: f-string format specs (JC-002) and the JC-003 note

Build exactly what `docs/judgment-calls.md` **JC-002** specifies — read it in
full; it is the spec, including every error case and its suggested fix — and
the JC-003 note. Also read requests 004 and 005 in `control/requests/`.

## Build

1. Lexer/parser: the spec is the literal text after the first `:` at bracket
   depth 0 inside a `{}`; parse `[<|>][0][width][,]`. Replace today's
   single "format specifications aren't supported" error.
2. Checker: per-type rules from JC-002 (int: align, width, `0`, `,`;
   float and str: align and width; everything else, optionals, `bool`,
   newtypes: compile error with the suggested fix). Every rejected form in
   JC-002 gets its own clear message at the spec's span.
3. Runtime: one padding/grouping helper; output must match Python exactly.
   Test it against Python-generated expectations (a script you don't commit
   is fine; say so).
4. Formatter keeps specs verbatim; tree-sitter parses the spec as its own
   token (highlight it, e.g. `@string.special`); parity passes.
5. JC-003: when `*` mixes `str` and `int`, the existing type error gets the
   note: string repetition isn't supported; to pad text, use a format spec
   such as `{s:>10}`.
6. **Examples:** rewrite the hand-rolled padding/grouping helpers in
   `examples/primes` and `examples/interest` to use specs, keeping
   `expected.stdout` byte-identical. Update their READMEs' "awkward"
   sections.

## Fixtures

`pass/fstring_specs` (every accepted combination, compared with Python),
and one `fail/fstring_spec_*` per rejected form in JC-002, plus
`fail/str_times_int_note`.

## Done when

All of the above with fixtures; examples unchanged in output and shorter;
the standard "Done means" holds.

## Result

**What changed**

- **Lexer** (`syntax/lexer.rs`): an f-string placeholder's expression now ends
  at the first `:` (spec), `!` (conversion) or debug `=` at bracket depth 0.
  The spec runs to the matching `}` and is parsed as `[<|>][0][width][,]`
  into `ast::FormatSpec` (on `FStrPiece::Expr` / `FStrPart::Expr`). Every
  syntax error from JC-002 has its own message at the spec's span:
  unsupported spec (with the precision and nested-`{…}` extra notes), empty
  spec (caret on the `:`), the `0` rule, and a width too large for `int`.
  The old blanket "format specifications aren't supported" error is gone.
  A bad spec is dropped, but the expression is still parsed and checked.
- **Checker** (`sema/check.rs`): per-type rules. `int` takes everything;
  `float`/`str` get "format spec `,`/`0` needs an `int`, but this is …";
  optionals and `bool` get "format specs don't apply to `T`" with the notes
  from JC-002 (the note quotes the user's expression and spec, e.g.
  `{str(count):>4}`, `str(done)`). JC-003: `str * int` / `int * str` get
  the string-repetition note.
- **Codegen/runtime**: `ouro_rt::show_spec` + `ouro_rt::Spec` is the one
  padding/grouping helper (code-point widths, sign before zeros, sign not
  grouped, never truncates; a huge width is an ordinary allocation, and
  capacity overflow goes to the out-of-memory runtime error). The default
  alignment (right for numbers, left for `str`) is resolved at compile time.
- **Formatter**: unchanged code (f-strings are already emitted verbatim);
  new test `format_specs_are_kept_verbatim`.
- **tree-sitter**: `interpolation` takes an optional `: format_spec`;
  `format_spec` is one token, highlighted `@string.special` (the `:` is
  `@punctuation.special`). New corpus test; parser regenerated; parity passes.
- **Examples**: `primes` drops `width_of`, `spaces`, `right_align` and
  `column_width` (99 → 75 lines); `interest` drops nine helpers, `money` is
  `"$" + f"{cents // 100:,}.{cents % 100:02}"`, rows and headings are single
  f-strings (204 → 140 lines). Both `expected.stdout` unchanged byte for
  byte. READMEs' "awkward" sections updated.

**Fixtures**: `pass/fstring_specs` (every accepted shape on int, float, str,
plus literals, calls, narrowed optionals, too-narrow widths). Its `.stdout`
was produced by running the same file with CPython (it is valid Python;
infinities/NaN are made without dividing by zero for that reason), and
`ouro run` matches it exactly. `fail/fstring_spec_*` (22 files): center, fill,
sign, alternate, precision, presentation_type, underscore, equals_align,
nested_width, conversion, debug, empty, zero_with_align, zero_with_comma,
zero_without_width, width_too_large, comma_on_float, zero_on_float,
comma_on_str, zero_on_str, optional, bool; and `fail/str_times_int_note`.
Every snapshot reviewed by eye.

**Python comparison**: `runtime/src/show_spec_cases.in` is a 735-row table
(12 ints incl. `i64::MIN/MAX`, 10 floats incl. nan/±inf/-0.0, 5 strs incl.
non-ASCII × every accepted spec) generated with Python's `format(value,
spec)`, checked by `show_spec_matches_python`. The generator scripts (for
the table and for the pass fixture's stdout) were throwaway and are not
committed.

**See it working**: `ouro run tests/fixtures/pass/fstring_specs.ouro`;
`ouro check tests/fixtures/fail/fstring_spec_precision.ouro`;
`ouro run examples/interest/main.ouro`.

**Judgment calls**

- `{x!r}` and `{x=}` are reported as `unsupported format spec `!r`` / `` `=` ``
  (JC-002 says each out-of-scope item is that error). The debug `=` is
  recognised only when followed by `}`, `:` or `!`, so `==`, `!=`, `<=`,
  `>=` are unaffected.
- Widths with a leading zero after the `0` flag (`{n:00}`, `{n:004}`) are
  "unsupported", per the grammar's "no leading zero" rule, though Python
  accepts them.
- Notes substitute the user's expression and spec instead of the literal
  `x`/`b`/`>4` in JC-002's wording (falls back to `x` for long expressions).
- The width-too-large error reads "this format spec width is too large for a
  64-bit `int`" with the usual "the largest `int` is …" note.

## Notes for controller

- **Newtypes don't exist in the compiler yet**, so the "format `.value`
  instead" note can't be reached or tested. Non-printable types are rejected
  by the existing "can't be formatted in an f-string" error first; when
  newtypes land, add the newtype case to `Checker::format_spec`.
- A placeholder of type `None` (a literal `None`) is already unprintable, so
  the spec error's `None` branch is reached only via `T | None`.
