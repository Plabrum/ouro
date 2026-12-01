# 013: Modules, imports, `private`, top-level values, and `Date` (full stack)

Needed by the ledger (v1 M3/M4: `from ledger import posting`, platform vs
domain code in separate files). **v1 rule:** done only when compiler,
tree-sitter grammar, formatter and language server all support it. Read
`docs/decisions.md` (Modules and files; Records → visibility; Contracts →
"Immutable top-level declarations are allowed"; Dates) and
`docs/architecture.md` (Modules and name resolution; Top-level
declarations; The generated Cargo project).

## Language (exactly what the docs specify)

- A file is a module, a directory is a package; no `__init__`. The project
  root is the directory passed to the CLI, or the directory of the file
  passed (`ouro run examples/ledger/main.ouro` → root `examples/ledger/`).
  `ledger/rules.ouro` is module `ledger.rules`.
- `from x import a, b` and `import x` (then `x.a`). No `import *`. Import
  cycles are errors that print the full cycle path. Unknown module / unknown
  name in module are errors at the import.
- `private` on a declaration or record field hides it outside its file
  (construction, `replace`, patterns and access of a private field outside
  the file are errors).
- Immutable top-level bindings `name = expr` / `name: T = expr`, lazily
  initialized (architecture.md: `thread_local!` + `OnceCell`, since `Rc` is
  not `Sync`). A self-referential initializer (directly or via other
  top-level values) is an error.
- Only `main.ouro`'s `main` is the entry point for `run`/`build`.
- **`Date`**: a prelude type (architecture.md lists `Date` in the prelude).
  Checked construction is `Date.of(year, month, day) -> Date | None`
  (controller decision: decisions.md asks for "a checked construction path"
  without a signature). Plus `.year`, `.month`, `.day` properties, `Eq` and
  `Ord` (`< <= > >=`, settled), and printing / `str(d)` in ISO form
  `2026-02-14` (a `Date` is printable). Nothing else until an example needs
  it.
- `Ord` on `str`, `int`, `float`, `Date` for `< <= > >=` (int/float/str are
  already done; add `Date`).

## Controller split

Two sessions: **013a** does the compiler (parser/AST, resolution, checking,
codegen, runtime, CLI) with every fixture listed below. **013b** does the
editor layers in "Every layer" (tree-sitter grammar + queries + parity,
formatter, LSP) for the same features. Your session's task file says which.

## Every layer

- Module graph, resolver across modules, checker, codegen (one Rust module
  per Ouro module, `pub(crate)` everywhere), CLI (`check <dir>` checks a
  project; `fmt <dir>`).
- tree-sitter: `import`, `from ... import`, `private`, top-level bindings.
- Formatter: imports (keep the user's order; one blank line after the
  import block), `private`.
- LSP: diagnostics in a multi-file project (the server checks the whole
  project containing the open file, using unsaved buffer contents for open
  files); **go-to-definition across files** (from an imported name to its
  declaration in the other module); hover on an imported name.

## Fixtures

Multi-file fixtures live in directories: `tests/fixtures/pass/NAME/main.ouro`
(+ other modules) and `NAME.stdout` next to the directory; extend the
harness, tree-sitter parity and formatter tests to walk them.
- `pass/`: `modules_basic` (package dir, `from`/`import`), `private_ok`
  (private used inside its own file), `toplevel_values`, `dates` (construct,
  compare, print, invalid date → None).
- `fail/`: `import_cycle`, `import_unknown_module`, `import_unknown_name`,
  `private_decl_access`, `private_field_construct`, `private_field_replace`,
  `toplevel_self_reference`, `date_eq_wrong_type`.

## Done when

- All fixtures pass; all four layers support every new form, including
  cross-file go-to-definition (tested via the LSP test harness).
- The standard "Done means" in `control/IMPLEMENTER.md` holds.
