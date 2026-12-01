# 011b: Compiler: generics, `Result`, `except`

Read `control/tasks/011-enums-match.md` in full: it is the spec. Do **only part 011b** as described in its "Controller split" section. Write your `## Result` at the bottom of this file, not the spec file.

## Note from the controller

Enums, `match` and patterns (011a) and modules/`Date` (013a) are on `mvp`.
`Result` lives in the prelude, written in Ouro. Also convert
`examples/interest` to use `except` on `T | None` (request 006) once it
works, keeping `expected.stdout` identical.

## Result

011b is done: generics, the prelude `Result`, and `except`, in the compiler
only (editor layers are 011c).

### What changed

- **Parser/AST:** `[T, U: Eq]` type parameters on `def`, `record` and `enum`
  (`Decl::type_params`); `x = e except err: <block>` / `x = e except: <block>`
  (`StmtKind::Let { except }`). The block is an indented block or one
  statement on the same line (`except: return None`).
- **Types:** `Type::Named(id, name, args)` carries type arguments;
  `Type::Param(id, name)`; `Type::subst`; `is_eq` is conditional on the
  arguments (`Page[T]` is `Eq` when `T` is).
- **Prelude:** `compiler/src/prelude.ouro` (`enum Result[T, E]` with `Ok` and
  `Err`, written in Ouro) is appended to every program as a last, hidden
  module (`sema/modules.rs`). Its names are visible everywhere
  (`Resolution::item_named`); `Ok`/`Err` are the only unqualified
  constructors (`Res::Ctor`). Labels that point into the prelude are dropped
  from diagnostics (it isn't a file), and LSP go-to-definition into it
  returns nothing.
- **Checker:** generic functions, records and enums; inference by
  unification on exact types (`Infer` in `sema/check.rs`), with the expected
  type (return type, annotation, field, argument) used to fill in what
  arguments don't determine (`Ok(1)` returned as `Result[int, str]`,
  `Tree.Leaf` as a `Tree[int]` field). Two arguments that need one `T` to be
  different types (`InvoiceId` vs `OrderId`) are an error naming both.
  `T: Eq` is checked at each call and enables `==` inside the body.
  Payload/field types are instantiated in construction, field access and
  patterns; the exhaustiveness checker substitutes too. `T | None`
  flattening is recorded per call (`Typed::flatten`) and codegen emits
  `.flatten()`.
- **`except`:** desugared in codegen to a `match` on `Ok`/`Err` or
  `Some`/`None`. The block must leave the function (error on the block
  otherwise). `Result` needs a name for the error (`except _:` ignores it);
  `T | None` takes none. `Typed::excepts` records which kind.
- **Codegen:** Rust generics (`fn f<t_T: Clone + PartialEq>`, generic
  structs/enums), turbofish on instantiated calls/constructions.
- **`examples/interest`** now uses `except` (`next_balance` is four lines);
  `expected.stdout` is unchanged.

### How to see it working

- `cargo test` (new unit tests: `generic_*`, `except_clauses` in
  `sema/check.rs`; `type_parameters`, `except_clauses` in the parser).
- Fixtures (all through the CLI): pass `generics_basic`, `generic_flatten`,
  `result_except`, `optional_except`, `enum_lifecycle`; fail
  `generic_distinct_types`, `generic_eq_bound`, `generic_eq_missing_bound`,
  `generic_cannot_infer`, `except_block_falls_through`,
  `except_not_fallible`, `result_discarded`.
- `ouro run examples/interest/main.ouro`.
- The v1 M2 variant conditions: `enum_lifecycle` (match on lifecycle; the
  approval day exists only on `Approved`/`Paid`), with `match_missing_case`
  (011a) for the rejected missing case.

### Judgment calls

- Type-parameter bounds: only `Eq` exists; a record or enum parameter can't
  have a bound (its `Eq` is conditional). Every parameter of a record/enum
  must appear in a field (error otherwise; it also keeps the generated code
  valid).
- Generic **methods** and methods on generic records are a clear "aren't
  supported yet" error (the task lists only `def f[T]`, records and enums).
- No explicit type application: when nothing determines a parameter the error
  says so and suggests giving the result a type from its context.
- Enum values (`enum Account(str)`, `.value`, `from_value`) skipped, as the
  spec says (no example needs them).
- The expected type only fills in parameters that the arguments leave open
  or that an argument fits inside (`Ok(1)` where `Result[int | None, E]` is
  expected); an argument's own type otherwise wins.
- `flatten` is handled for a generic function whose result is exactly
  `T | None`. `list[T | None]` or `T | None` *arguments* with an optional `T`
  aren't re-flattened/wrapped.
- The formatter keeps generic declarations and `except` bindings verbatim
  (a safe stopgap so `ouro fmt` can't drop them); 011c makes it real.
- The editor test lists (`PENDING_011C` in `compiler/tests/editors.rs`, the
  `pending` table in `editors/nvim/test/check.lua`, an `interest` filter in
  `compiler/tests/examples.rs`) skip the new fixtures and `examples/interest`
  until the grammar learns the syntax.

## Notes for controller

- 011c should delete the three skip lists above and add the grammar,
  queries, formatter and LSP for generics and `except` (hover on `Ok`/`Err`
  currently shows `Result.Ok`; go-to-definition on it is suppressed because
  the prelude has no file).
- A user may define their own `Result` type; it shadows the prelude's for
  type names, but `Ok`/`Err` still build the prelude's. Probably fine; worth
  deciding if it should be an error.
- `ouro fmt` leaves `except` and generic headers exactly as written
  (including long lines); see 011c.
