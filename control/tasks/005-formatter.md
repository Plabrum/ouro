# 005: `ouro fmt`

v0 milestone 2, formatter half (`docs/v0.md` §2, "The formatter has one style
and no options"). Read `docs/v0.md` and `docs/architecture.md` (Parser:
"Comments" — the lexer keeps comments in a side table; the formatter attaches
each comment to the nearest node, as Ruff's formatter does).

## Build

1. `compiler/src/fmt/`: AST + comment side table → canonical source. One
   style, no options. Black/Ruff-like house style, adapted to Ouro:
   - 4-space indentation, max line width 88; lines that don't fit break
     inside brackets with one item per line and a trailing comma (Black's
     "magic trailing comma" is **not** needed; keep it simple and
     deterministic).
   - Spaces around binary operators and `=`/`->`/`:` in annotations per PEP 8
     (`x: int = 1`, `def f(a: int, b: int = 2) -> int:`, keyword args
     `f(a=1)` without spaces). Normalize string quotes to `"` unless that
     would need more escapes. Preserve f-string contents exactly.
   - Exactly two blank lines between top-level declarations, at most one blank
     line inside a body (preserve a single blank line where the user had one
     or more).
   - Comments: own-line comments stay attached to the following statement or
     declaration (or trailing at the end of a block if nothing follows);
     end-of-line comments stay at the end of the same line, two spaces before
     `#`. A comment is never moved in a way that changes what it refers to,
     and is never dropped. Normalize `#comment` to `# comment` only if that's
     what Ruff does (it doesn't for `#!`/`#:`; keep it simple: leave comment
     text exactly as written).
   - The formatter refuses to format a file with syntax errors: print the
     diagnostics (same rendering as `ouro check`) and exit 1, leaving the
     file untouched.
2. **CLI**: `ouro fmt <file|dir>` rewrites files in place (only if changed);
   `ouro fmt --check <file|dir>` writes nothing, lists files that would
   change (`would reformat: path`), exits 1 if any. Expose a library function
   `format_source(&str) -> Result<String, Diagnostics>` so the language server
   (task 006) produces identical output.
3. **Tests**:
   - Every fixture (`tests/fixtures/**/*.ouro`, and `examples/**/*.ouro` when
     present) that parses: formatting is idempotent (`fmt(fmt(x)) ==
     fmt(x)`), formatting preserves the AST (parse both, compare ASTs with
     spans ignored), and every comment survives with the same text and the
     same "attached to" node.
   - Every `pass/` fixture is already formatted (`ouro fmt --check
     tests/fixtures/pass` exits 0). Reformat the existing pass fixtures once
     if needed and commit that separately.
   - Formatter unit tests: `tests/fmt/NAME.in.ouro` → `NAME.out.ouro` pairs
     for long-line breaking, comment placement (own-line, trailing,
     end-of-block, between functions, inside if/elif/else), blank-line
     normalization, quotes, nested expressions with precedence (parens kept
     only where needed or where the user wrote them — keep user parens; never
     add or remove parens that change meaning).

## Done when

- `ouro fmt --check tests/fixtures/pass` exits 0.
- Idempotence, AST-preservation and comment-preservation tests pass over
  every fixture.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

**What changed**

- `compiler/src/fmt/doc.rs`: a small Wadler/Prettier-style document IR and
  printer (groups that print flat if they fit in 88 columns, otherwise break;
  hard lines, end-of-line comment suffixes, own-line comments).
- `compiler/src/fmt/mod.rs`: `format_source(&str) -> Result<String,
  Diagnostics>` (also re-exported as `ouro::format_source`; `Diagnostics =
  Vec<Diagnostic>`, spans in `FileId(0)`). It parses, refuses on any syntax
  error, and prints the AST plus the lexer's comment side table.
- `ouro fmt <file|dir>` rewrites only changed files (prints `reformatted:
  path`); `ouro fmt --check <file|dir>` writes nothing, prints `would
  reformat: path`, exits 1 if any. A file with syntax errors gets the same
  diagnostics `ouro check` prints for it, stays untouched, and the exit code
  is 1. Unreadable files exit 2.
- Tests (`compiler/tests/fmt.rs`): over every parsing file in
  `tests/fixtures/**`, `examples/**` (none yet) and `tests/fmt/**`:
  idempotence, AST equality with spans stripped, and comment placement (text,
  own-line vs end-of-line, the token gap it sits in ignoring commas, and for
  own-line comments how many blocks enclose it). Also `ouro fmt --check
  tests/fixtures/pass` exits 0, the `tests/fmt/NAME.in.ouro` →
  `NAME.out.ouro` pairs (long lines, comments, blank lines, quotes,
  precedence; `UPDATE_SNAPSHOTS=1` regenerates them), and CLI tests for
  rewrite/--check and refusing syntax errors.
- One pass fixture was reformatted, in its own commit:
  `strings_and_comments.ouro` (an over-indented comment is moved to its
  statement's indentation, and there are now two blank lines before the
  comment at the end of the file).
- `unimplemented_commands_exit_2` in `tests/fixtures.rs` now only checks
  `lsp`.

**How to see it**

    cargo run -q -- fmt --check tests/fixtures/pass     # exits 0
    cargo run -q -- fmt tests/fmt/comments.in.ouro      # (rewrites it; git checkout after)
    diff tests/fmt/long_lines.in.ouro tests/fmt/long_lines.out.ouro

**Judgment calls**

- A broken bracket list always gets a trailing comma, even with a single
  item (Black omits it for one item). The task asks for one item per line
  with a trailing comma, and this is simpler.
- Spaces around every binary operator, including `**` (Black/Ruff hug
  simple `**` operands). The task says to put spaces around binary operators,
  and the fixtures already write `a ** 2`.
- Outside brackets nothing can break, so a statement too long with no
  brackets stays long. Parentheses are never added or removed.
- Breaking inside brackets: a parenthesized expression puts its content on
  its own lines; chains of the same precedence (`+`/`-`, `*`/`/`/`//`/`%`,
  `and`, `or`) break before each operator; conditional expressions break
  before `if` and `else`. Types and field access never break.
- Quotes: `"` unless the content has more `"` than `'`. Quote escapes are
  adjusted to match (`'it\'s'` → `"it's"`); all other escapes are kept as
  written. F-strings are kept exactly as written, including their quotes.
- Number literals are normalized as Ruff does (`0X`→`0x`, hex digits upper
  case, `E`→`e`); `_` separators are kept.
- Comments: an end-of-line comment is attached after the innermost node that
  encloses it, so it only forces the brackets it was written in to break.
  An own-line comment after the last statement of a block stays in the block
  if it is indented deeper than the block's header (Ruff's rule); comments
  before `elif`/`else` go at the `if`'s level. Comment text is kept exactly,
  including `#comment` without a space.
- Blank lines: at most one inside a body (none at the start of a block or
  before `elif`/`else`); at the top level exactly two after a declaration
  (also before a trailing comment, as Ruff does), and a comment directly
  above a declaration stays attached (two blank lines if the source had any).
  Between top-level comments, up to two blank lines are kept.
- Line width is measured in characters; end-of-line comments don't count
  towards it.
