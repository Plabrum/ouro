# 007: Hover, go-to-definition, unused warnings

v0 milestone 4 (`docs/v0.md` §4). The language server (`compiler/src/lsp`)
and its headless Neovim test harness (`editors/nvim/test/`) already exist.

## Build

1. **Warnings** in the checker, exactly what v0.md asks for: *unused
   bindings* (locals, including ones bound in branches) and *unused
   functions* (top-level functions never referenced, other than `main`).
   Unused parameters are **not** warned about. A binding named `_` or
   starting with `_` is exempt (Python convention); the warning's note says
   "prefix it with `_` if this is intentional". Warnings render with
   `warning:` in `ouro check` and don't change the exit code. `ouro run` and
   `ouro build` print them to stderr before building, like cargo. In the
   editor they arrive with warning severity.
   Fixtures: `tests/fixtures/warn/NAME.ouro` + `NAME.stderr`, checked with
   exit code 0. Make sure no pass fixture or example triggers a warning (fix
   the fixture if one does; warnings in examples are noise).
2. **Hover** (`textDocument/hover`): on a name use or binding, show its type
   in Ouro syntax (`x: int | None`, or for a function the full signature
   `def f(a: int, b: str) -> bool`). On a narrowed use, show the narrowed
   type. On a literal or nothing interesting, return null.
3. **Go-to-definition** (`textDocument/definition`): from a use of a local,
   parameter or function to its binding/declaration within the file. From a
   keyword argument name to the parameter. Built-ins return nothing.
4. Both must work on files with errors elsewhere (resilience): add tests
   where an unrelated function has a syntax error.
5. Extend the headless Neovim test: hover over a parameter use shows its
   type; `vim.lsp.buf.definition()` moves the cursor to the binding; a
   warning appears as a WARN diagnostic.

## Done when

- v0 milestone 4 pass conditions hold, each proved by a named test or
  fixture: hover shows type; go-to-definition jumps within the file;
  warnings in `ouro check` and in the editor without failing the build.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

v0 milestone 4 holds. What changed:

- **Warnings** (`compiler/src/sema/unused.rs`, run from `sema::analyze`):
  `` `x` is never used `` for an unused local binding (including ones in
  branches) and ``function `f` is never called`` for a top-level function
  no other function references, each with the note "prefix it with `_` if
  this is intentional". Parameters, `main`, and `_`-prefixed names are
  exempt. They render as `warning:` in `ouro check` (exit code unchanged),
  `ouro run`/`ouro build` print them to stderr before building (that path
  already existed), and the editor gets severity 2 (WARN).
- **Hover / go-to-definition** (`compiler/src/lsp/nav.rs`): `nav::at` finds
  the name at an offset (a use, a binding, a `def` name, or a keyword
  argument) from the checker's tables. Hover shows `name: T` (the narrowed
  type on a narrowed use) or `def f(a: int, b: str) -> bool`; literals,
  keywords, whitespace and built-ins give `null`. Definition goes from a
  use to its local/parameter binding or `def` name, and from a keyword
  argument to the parameter; built-ins give `null`. `lib.rs` gains
  `ouro::analyze` (module + typed tables + diagnostics) for this.
  `lsp/analysis.rs` adds `hover`, `definition`, and `LineIndex::offset`
  (UTF-16 position to byte offset); the server advertises `hoverProvider`
  and `definitionProvider`.
- Neovim README mentions `K` and `CTRL-]` (Neovim's default LSP mappings).

**How to see it working** (each pass condition has a named test):

- Hover shows type: `lsp::nav::tests::hover_shows_types_in_ouro_syntax`,
  `tests/lsp.rs::hover_shows_types`, and step 4 of
  `editors/nvim/test/lsp.lua` (`vim.lsp.buf.hover()` on a parameter use
  opens a float containing `acc: int`).
- Go-to-definition: `lsp::nav::tests::definition_jumps_to_bindings_and_declarations`,
  `tests/lsp.rs::definition_jumps_within_the_file`, and step 5 of
  `lsp.lua` (`vim.lsp.buf.definition()` moves the cursor to the parameter).
- Resilience: `lsp::nav::tests::works_with_a_syntax_error_in_another_function`,
  `tests/lsp.rs::navigation_works_with_a_syntax_error_elsewhere`; hover is
  also part of `no_panic_on_any_prefix` (cursor at each cut) and
  `tests/deep.rs`.
- Warnings in `ouro check` without failing: `tests/fixtures/warn/`
  (`unused_local`, `unused_in_branch`, `unused_function`), checked by
  `fixtures_warn` (exit 0, stderr = snapshot);
  `run_prints_warnings_then_runs` for `ouro run`. In the editor:
  `tests/lsp.rs::warnings_have_warning_severity` and step 6 of `lsp.lua`
  (a WARN diagnostic matching `ouro check`). I checked the three new
  Neovim steps fail when their expectations are wrong.
- By hand: `ouro check tests/fixtures/warn/unused_function.ouro; echo $?`.

No pass fixture triggers a warning; there is no `examples/` directory yet.
No fail snapshot changed.

**Judgment calls**

- A function that is only called from its own body counts as unused (as in
  rustc). Mutually recursive pairs that nothing else calls are not
  reported (simple reference counting, not reachability from `main`).
- A file without `main` gets no unused-function warnings: `ouro check`
  treats such a file as a library module (`fail/run_no_main.ouro`), whose
  functions exist for other files to call.
- Unused warnings stay quiet where an error may be the cause: no local
  warnings in a function containing a syntax error or an unknown name
  (`subtotl` is usually a misspelled use of `subtotal`, so warning about
  `subtotal` would just repeat the error), and no function warnings in a
  file with any syntax error (recovery may have dropped the only call).
  This keeps `fail/unknown_name.ouro` at its one diagnostic and the
  half-typed Neovim check at its two. `Resolution` gained an `unknown`
  list of unresolved name spans for this.
- Messages: `` `x` is never used `` / ``function `f` is never called``
  (functions can't be values yet, so "called" is the only way to use one).
- Hover content is a Markdown ```` ```ouro ```` code block. Built-ins hover
  to `null` rather than an invented signature.
- Hover/definition on a binding or `def` name itself returns that name's
  own location (as rust-analyzer does).
- The checker's unit-test helpers now look at errors only; warnings are
  tested in `sema::unused`.

## Notes for controller

- `no_panic_on_any_prefix` now also hovers at every cut, so `cargo test
  --test lsp` takes ~40 s in a debug build (was ~25 s).
