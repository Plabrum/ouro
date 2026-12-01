# 048: Tooling consistency sweep

Read `control/IMPLEMENTER.md`. Tasks 038, 042 and 047 changed the parser's
error recovery and the lexer (a header line inside an unclosed bracket ends
it; `{` and stray `except` get their own errors). Check that every tool
still agrees on every program we have. Keep it short.

For every `.ouro` file under `tests/fixtures/{pass,warn,trap}`, `examples/`
and every ` ```ouro ` block in `docs/guide.md`:

1. `ouro fmt` is idempotent and preserves meaning: `fmt(fmt(x)) ==
   fmt(x)`, and for `pass` fixtures, the formatted program still runs with
   identical stdout.
2. Tree-sitter parity: no ERROR/MISSING nodes for files the compiler
   accepts; for every `fail` fixture whose error is a **syntax** error, the
   tree-sitter tree has an ERROR/MISSING node (report mismatches; fix the
   grammar where it's clearly the grammar's bug).
3. LSP robustness: for each example file, truncate it at every line
   boundary (and at 5 random columns per line for one file), send it to
   the server as a didChange, and assert: no crash or panic, a response
   within 2 s, and every diagnostic range inside the document.

Find what existing tests already cover (`compiler/tests/{fmt,editors,lsp,
cli}.rs`) and extend rather than duplicate; keep any new test under ~20 s
(sample if needed and say how). Every bug → fix + regression test.

Respect the machine limits. Before `IMPLEMENTER DONE`: `git merge mvp`,
suite green, `git status` clean, every file in your Result committed.

Done when a table of checks → result is in your Result and the standard
"Done means" holds.

## Result

Found no compiler, formatter or LSP bugs. The only mismatches were tree-sitter
being more lenient than the compiler on 28 syntax-error fixtures; I did not
change the grammar (see below). New tests: `compiler/tests/consistency.rs`
(3 tests, ~8 s) and one in `compiler/tests/lsp.rs` (~17 s).

| # | Check | Corpus | Result | Covered by |
|---|-------|--------|--------|------------|
| 1a | `fmt` idempotent, AST and comments preserved | all `.ouro` under `tests/fixtures` and `examples` (incl. warn/trap) | pass (already tested) | `fmt.rs` |
| 1b | `fmt` idempotent | 25 guide blocks | pass | new `guide_blocks_format_stably_and_still_run` |
| 1c | formatted program prints identical stdout | `pass` fixtures: already formatted (`pass_fixtures_are_formatted`), so fmt is a no-op. Guide blocks with an `output` block: `fmt` changes many of them, so each changed one is re-run and compared. Examples are unchanged by fmt. | pass | same new test |
| 2a | tree-sitter: no ERROR/MISSING | pass fixtures and examples | pass (already tested) | `editors.rs` |
| 2b | tree-sitter: no ERROR/MISSING | warn, trap and guide blocks | pass | new `warn_trap_and_guide_blocks_parse_with_tree_sitter` |
| 2c | tree-sitter ERROR on syntax-error `fail` fixtures | fixtures the parser rejects (`format_source` is `Err`) | **28 mismatches**, all in the `LENIENT` allowlist, none fixed | new `syntax_error_fixtures_have_tree_sitter_errors` |
| 3 | LSP: no crash, answer within 2 s, ranges inside document | every example truncated at each line boundary (every 2nd for files over 100 lines, to keep ~17 s) plus 5 pseudo-random columns per line of `examples/life/main.ouro`; sent as `didChange`; server must still answer hover | pass | new `truncated_examples_get_prompt_in_range_diagnostics` |

**The 28 tree-sitter mismatches** (parsed with no ERROR, compiler rejects):
layout the scanner doesn't police (`syntax_bad_indent`, `syntax_bad_dedent`,
`syntax_tab_indent`, `cascade_cut_return`); literal validation
(`syntax_number_literals`, `syntax_int_too_large`); f-string format-spec and
quote rules (`fstring_spec_*` x19, `fstring_nested_same_quote`); depth limits
(`rt_003/004/006`); chained comparison (`syntax_chained_comparison`).

Judgment calls:
- I treated none of these as "clearly the grammar's bug". The grammar exists
  for highlighting, indentation and folding while typing, and making the
  scanner reject stray indents or tabs would make highlighting worse
  mid-edit. The `LENIENT` list is an exact-match allowlist with the reasons
  in a doc comment: a new gap, or a gap closed without updating the list,
  fails the test. If you want any class closed (indentation and chained
  comparison are the best candidates), it is a grammar/scanner change plus
  removing the names from `LENIENT`.
- "Syntax error" is defined as the parser rejecting the file (the same
  condition `ouro fmt` refuses on), not by message text.
- The LSP sweep sends truncations through the real `ouro lsp` binary with all
  modules of each example opened first, so cross-module diagnostics are
  exercised.
