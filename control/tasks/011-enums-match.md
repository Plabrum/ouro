# 011: Enums, `match`, generics, `Result`, and `except` (full stack)

Second slice of v1 milestone 2 (`docs/v1.md` §2). **v1 rule:** done only
when compiler, tree-sitter grammar, formatter and language server all
support it. Records (task 010) already exist. Read `docs/decisions.md`
(Enums, ADTs, and patterns; Errors; Types → Generics; Equality; Calls and
construction) and `docs/architecture.md` (Patterns, Exhaustiveness,
Desugaring: `except`, Lowering: Enums).

## Controller split (read this first)

This task is split into three sessions. Each one does only its part, and
the spec above is shared:

- **011a**: compiler for enums (unit + payload cases, qualified
  construction, capitalization rule, recursive enums), `match`/`case` with
  every pattern form (including list and tuple patterns), exhaustiveness
  and reachability (`sema/exhaust.rs`), match narrowing, return-path
  analysis through `match`, codegen. Fixtures: `enum_basic`,
  `match_patterns`, `match_optional`, `recursive_enum`, `list_patterns`,
  `tuple_patterns`, and the fail fixtures `match_*`, `enum_*`,
  `pattern_wrong_type`, `list_pattern_not_exhaustive`.
- **011b**: compiler for generics (`def f[T]`, `[T: Eq]`, generic records
  and enums, inference, distinct types, conditional `Eq`, flattening),
  the prelude `Result` enum, `except` on `Result` and `T | None`.
  Fixtures: `enum_lifecycle`, `generics_basic`, `generic_flatten`,
  `result_except`, `optional_except`, and the fail fixtures `generic_*`,
  `except_block_falls_through`, `result_discarded`.
- **011c**: editor layers for everything in 011a and 011b: tree-sitter
  grammar and queries (constructors as `@constructor`, `match`/`case`,
  patterns, type parameters, `except`), parity, formatter (all new forms;
  idempotence and comment tests), LSP (hover on constructors, pattern
  bindings, instantiated generic signatures; go-to-definition to variants).

Your session's task file (`011a-*.md`, `011b-*.md`, `011c-*.md`) says which
part is yours.

## Language (exactly what the docs specify)

- `enum Name:` / `enum Name implements Eq:` / `enum Name[T, E]:` with unit
  cases and cases with **named** payload fields. Constructors are qualified
  in expressions (`Shape.Circle(radius=2.0)`, `Account.SUPPLIES_EXPENSE`);
  payload args follow Python call rules (positional or named). `Ok`, `Err`
  and `None` are the only unqualified constructors.
- Capitalization rule: user-defined types and variants must be capitalized
  (error otherwise, with a note explaining the pattern rule).
- `Result[T, E]` is a **stdlib enum written in Ouro** (`Ok(value: T)`,
  `Err(error: E)`), in a prelude source file shipped with the compiler, not
  a compiler special case beyond prelude visibility.
- **Generics, minimal:** `def f[T](...)` and `def f[T: Eq](...)` (bound
  syntax per decisions.md), generic enums and records (`record Page[T]:`),
  inference by unification on exact types — distinct types stay distinct
  (`same(a: T, b: T)` with an `InvoiceId` and an `OrderId` is an error naming
  both). Conditional `Eq` (`Page[T]` is `Eq` when `T` is). Optional
  flattening when `T` is itself optional (architecture.md "Flattening and
  generics" — codegen inserts `.flatten()`). Only what's specified: no
  higher-kinded types, no explicit type application syntax unless the docs
  have one.
- `match`/`case` **statement** with patterns: literals, `None`, `_`,
  lowercase bindings, constructors (unqualified, resolved against the
  scrutinee's type) with positional or named sub-patterns, record patterns
  with named fields (`case Invoice(state=Draft):`), nesting, or-patterns
  `A | B`, `p as name`, guards `case X if cond:`, **list patterns**
  `case []:` / `case [first, *rest]:` and **tuple patterns** `case (x, y):`
  (lists and tuples exist from task 012), all in the exhaustiveness checker.
- **Exhaustiveness and reachability** (Maranget usefulness, architecture.md):
  missing cases are errors listing an example uncovered value; unreachable
  arms are errors on the arm; guards count as possibly failing. Matching on
  `T | None` with `case None:` / `case x:` works (decisions.md example).
  `match` arms narrow the scrutinee path.
- Return-path analysis understands `match` (every arm returns → statement
  always returns; code after it is unreachable).
- `x = e except err: <block>` on `Result` and `x = e except: <block>` on
  `T | None`; the block must exit the function (error otherwise, pointing at
  the block). Discarding a `Result` still needs `_ =`.
- Enums with values (`enum Account(str): X = "5100"`), `.value`,
  `from_value(...) -> T | None`: **only if an example needs them.** None of
  the planned examples do yet, so skip them and say so in your Result.
- Recursive enums (payload refers to the enum) are allowed; codegen boxes the
  payload in `Rc`.

## Every layer

- Parser/AST, resolver, checker, exhaustiveness (`sema/exhaust.rs`),
  desugaring of `except`, codegen (Rust enums, `match`), prelude.
- tree-sitter grammar + queries (constructors highlighted as
  `@constructor`, `match`/`case` keywords, patterns), parity test.
- Formatter for all new forms, with idempotence/comment tests.
- LSP: hover on a constructor shows the variant with its payload fields;
  hover on a pattern binding shows its type; go-to-definition from a
  constructor use or pattern to the variant; from a generic call, hover
  shows the instantiated signature.

## Fixtures

- `pass/`: `enum_basic` (unit + payload cases, qualified construction,
  match), `enum_lifecycle` (the v1 shape: `InvoiceState` with
  `Draft`/`Approved(on: ...)` inside an `Invoice` record — use an `int` day
  number for the date until `Date` lands — the approval date exists only on
  approved invoices), `match_patterns` (nesting, or, as, guards, literals,
  record patterns), `match_optional`, `generics_basic` (generic function,
  generic record with conditional Eq, bound `T: Eq`), `generic_flatten`
  (`first[T]` instantiated at `int | None`), `result_except`,
  `optional_except`, `recursive_enum`, `list_patterns` (recursive sum via
  `[first, *rest]`), `tuple_patterns` (an expression tree evaluated with
  recursion).
- `fail/`: `match_missing_case` (lists the uncovered case),
  `match_unreachable_arm`, `match_guard_not_exhaustive`,
  `enum_unqualified_constructor`, `enum_lowercase_variant`,
  `enum_unknown_variant`, `pattern_wrong_type`, `except_block_falls_through`,
  `result_discarded`, `generic_distinct_types` (InvoiceId vs OrderId),
  `generic_eq_bound` (passing a float to `T: Eq`), `list_pattern_not_exhaustive`, `enum_eq_not_implemented`.

## Done when

- The v1 M2 pass conditions about variants hold (match on lifecycle; date
  exists only on approved invoices; missing case rejected), each proved by a
  named fixture listed in your Result.
- All four layers support every new form, with tests.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.
