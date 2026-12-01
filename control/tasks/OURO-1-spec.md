# OURO-1 implementation spec: `raises` / `raise` / `try` / `except` over typed errors

Design lead: Opus. Implementer: Sonnet. Ticket: `tt issue show OURO-1`.
Repo: `/home/phil/repos/ouro`. Work and commit **directly on `main`** (Phil's
tt workflow), committing after each phase. This ticket **authorizes edits to
`docs/`** (decisions.md, guide.md, architecture.md, v1.md) and to the example
READMEs, despite `control/IMPLEMENTER.md` ("never edit docs/"). Every other
rule in `control/IMPLEMENTER.md` applies: diagnostics never mention Rust,
`CARGO_BUILD_JOBS=2`, the shared `CARGO_TARGET_DIR=$HOME/repos/ouro-target`
for generated programs, `UPDATE_SNAPSHOTS=1 cargo test` to regenerate
snapshots (review each one by eye), timeouts on everything you run, small
reads (`grep -n`, `sed -n`), never print `parser.c`/`grammar.json`.

Guiding rule from the ticket: **push the complexity into the compiler, not
the user.**

---

## 0. Where things stand today (read before coding)

- `compiler/src/prelude.ouro` defines `enum Result[T, E]: Ok(value: T) / Err(error: E)`.
  `sema/resolve.rs::prelude_ctor` puts `Ok`/`Err` in scope unqualified.
- `x = e except err: block` / `x = e except: block` is `StmtKind::Let { except: Some(Box<Except>) }`
  (`syntax/ast.rs`). Parsed in `syntax/parser.rs::except_clause` (~line 2048).
  `try`, `except`, `raise`, `finally` are `TokenKind::Reserved(..)` in
  `syntax/lexer.rs` (`RESERVED`), with messages in `parser.rs::reserved_message`.
- Checker: `sema/check.rs::except_let` (~1908) handles `Result` (via
  `prelude_result()`) and `T | None`; records `typed.excepts: HashMap<Span, ExceptKind>`.
  `expr_stmt` adds the "a `Result` may be an `Err`" note.
- Codegen: `codegen/rust.rs::except_expr` (~1083) lowers to a Rust `match`.
  Comprehensions (`comprehension`/`comp_chain`, ~1589) lower to iterator chains
  with **closures** — a `return`/`break` inside them would not leave the Ouro
  function. Contract values are structs of `fn` pointers (`contract_decl`,
  `impl_decl` ~800–950); `impl_decl` already emits adapter closures when generic
  conversion is needed.
- Bindings are block-scoped and never escape a block (`resolve.rs`); no
  shadowing; no reassignment.
- There are **no function values and no lambdas** (`lambda` is rejected), so
  "failing calls in lambdas/higher-order functions" doesn't arise yet. The only
  indirect calls are contract hooks called through a contract value.
- Runtime traps (overflow, div by zero, stack, OOM) exit 101 via
  `ouro_rt::run_main`'s panic hook. **Unchanged by this ticket.**
- `docs/decisions.md` "Errors" section still describes `Result` (it was not
  actually revised yet). This ticket rewrites it (Phase 6).

---

## 1. Decisions (normative)

### 1.1 Error types
- An **error type** is a user-declared, **non-generic `record` or `enum`**.
  Not built-ins (`str`, `int`, ...), not optionals, tuples, lists, newtypes,
  contracts, modules, type aliases that resolve to those, and not generic
  types (`Problem[int]`) — "error types can't take type parameters yet".
  A type alias that names an allowed record/enum is fine.
- Error types are ordinary data otherwise: they can be constructed, stored,
  printed via fields, matched, and need not implement `Eq`.

### 1.2 `raises` in signatures
- Grammar: `def name[TP](params) -> Ret raises E1 | E2:`. `raises` follows the
  return type (which is always present in Ouro). The list is a `|`-separated
  list of type expressions. Reuse the type-expression parser and require each
  member to be an error type.
- `raises E1 | E2` is a **set of nominal types**, not a sum type value. Order is
  kept for display only. Duplicates are an error.
- Allowed on: top-level `def`, record methods (`def` inside `record`), contract
  hooks (required and default), module/posting hook implementations.
  Not allowed on `property` (error, suggest a method) and not on `main`.
- A `def` without `raises` **cannot fail**.
- **Exact, not a superset**: every type in a written `raises` clause must
  actually be able to escape the body (a `raise`, or a call that raises it,
  not caught by a `try`/`except` that fully covers it). Otherwise an error
  ("declares `raises E`, but nothing in it raises `E`"). Exemptions, because
  the signature is fixed elsewhere: contract **required** hooks (no body),
  contract **default** hooks, and posting/module hooks whose signature was
  **omitted and inherited** from the contract.
- **Contracts:** an implementation hook's `raises` must be a **subset** of the
  contract hook's `raises`. A call through a contract value (`rule.entries(x)`)
  uses the contract hook's set; a direct call (`X.entries(x)`) uses the
  implementation's own set. Posting hooks with an omitted signature inherit the
  contract hook's set.
- **No inference anywhere.** There are no lambdas; every function signature is
  written (or inherited from a contract).
- Function types: there are none yet. Record in decisions.md that when function
  values arrive, their types carry `raises`.

### 1.3 `raise`
- `raise <expr>` is a statement. `<expr>`'s type must be an error type. It exits
  (like `return`) — `flow::stmt_flow` returns `Exits`; code after it is
  "unreachable code".
- Bare `raise` (no value) re-raises the error currently being handled. Allowed
  only lexically inside an `except` handler block (a `try` clause, or a
  one-line `x = e except ...:` block that caught an error — **not** one that
  handled a `None`). Elsewhere: error.
- `raise X from Y`: parse error, "put the cause in a field of the error".
- Success returns plainly: `return x`. No `Ok`.

### 1.4 Propagation (option A: no marker)
- A call to a function whose (effective) `raises` set is non-empty **is a
  failing call**. Its errors pass up automatically; nothing is written at the
  call site. `?` does not exist.
- Each error raised at a site (failing call or `raise`) travels outward through
  the enclosing `try` bodies / one-line `except` expressions of the same
  function. If one **fully covers** that error type (see 1.5), it stops there;
  otherwise it continues outward. At the function boundary every remaining type
  must be in the function's `raises`; otherwise an error **at the site**.
- Failing calls are allowed anywhere an expression is: arguments, f-strings,
  conditional-expression arms (only the evaluated arm runs), `and`/`or`
  operands (short-circuit preserved), `match` scrutinees, `return` values,
  comprehension elements/filters/iterables (Phase 3 lowers those comprehensions
  as loops), record constructors, `replace(...)`.
- Not allowed: in a **top-level value initializer** (error: compute it in a
  function). Field defaults are constants already.
- Expression statement: a failing call whose result is `None` is a fine
  statement; a non-`None` result still needs `_ = f()` (existing rule, minus
  the `Result` note).

### 1.5 `try` / `except`
Grammar (statement):
```
try:
    <block>
except <pattern> [if <guard>]:
    <block or one simple statement on the same line>
except ...:
    ...
```
- At least one `except`. **No `else`, no `finally`** (parse errors with
  Ouro-way notes, see §4).
- `except:` (no pattern) means `except _:`.
- Bindings made in the `try` body or a handler stay in that block (same as
  `if`), consistent with the rest of the language.
- **Pattern forms** (normal pattern grammar, resolved specially against the
  set R of error types that can reach this `try` from its body):
  - `_` / bare `except:` — every type in R.
  - lowercase `name` — catches every type still uncovered at this clause; allowed
    only if that is exactly one type, and `name` has that type. Otherwise
    error ("`e` would be `A` or `B`").
  - `TypeName` — a **type pattern** (new): an error type in R, matches all its
    values. For a record this is already a valid record pattern; for an enum
    name it is new and valid only in `except`. `TypeName as e` binds `e: TypeName`.
  - `Variant` / `Variant(p, ...)` — a case of exactly one enum in R. None: error
    "no error raised in this `try` has a case `V`". Several: error "`V` is a case
    of both `A` and `B`" (note: catch the type and `match` inside).
  - `Record(field=p, ...)` — record pattern for a record in R.
  - `p1 | p2` — each alternative resolved on its own; alternatives may belong to
    different types; existing or-pattern binding rules (same names, same types)
    apply, so `as e` over alternatives of different types is an error.
  - `p as name`, nested sub-patterns, guards: as in `match`.
  - Anything else at top level (literal, tuple, list, `None`): error
    "an `except` pattern must match an error: a type, one of its cases, or `_`"
    (tuple: note "to catch several types, write `except A | B:`").
  - A type pattern naming an error type not in R: "`E` is never raised in this `try`".
- **Coverage/exhaustiveness**: for each type T in R, the rows are the unguarded
  clause alternatives that apply to T (wildcards count). T is **fully covered**
  iff `exhaust::missing` finds nothing. Fully covered types stop here; any
  other type in R (not covered, or partially covered) passes up as a whole type
  and must be caught further out or declared. When a partially covered type
  reaches an undeclared boundary, the error gets an extra note naming a missing
  case (`exhaust::show`).
- **Reachability**: a clause whose every alternative is useless (applies to no
  type in R, or `exhaust::useful` is false against earlier unguarded rows of its
  type) is an error "this `except` can never run". (Same strictness as `match`.)
- A `try` whose body can raise nothing: error "nothing in this `try` can raise".
- Errors raised **inside handler blocks** (a `raise`, a re-raise, a failing call)
  are not seen by sibling handlers; they go to the next enclosing context.
- Order across different types doesn't matter (a value has one type); order
  within a type does (first matching clause wins).
- Flow: a `try` statement `Exits` iff its body exits and every handler exits.
  No narrowing facts flow out of a `try`.
- **Tail calls**: a self call in `return` position inside a `try` body is a
  tail call only if the current function has no `raises` (then the call can't
  raise, so the `try` can't observe it). Otherwise it's an ordinary call so the
  `try` still catches its errors.

### 1.6 One-line `x = expr except ...:` binding
- Stays. Two meanings, decided by the right-hand side:
  1. **RHS can raise** (contains at least one failing call not already handled
     inside it): the clause handles **all** errors raised by the whole RHS
     expression (a whole-expression catch-all). The bound value has the RHS's
     type unchanged — **including `T | None`**: errors take precedence, the
     `None` is not unwrapped (handle it with a second `except:` line). Clause forms:
     - `except:` / `except _:` — ignore the error.
     - `except e:` — `e` has the error type; allowed only if the RHS raises
       exactly one type (else "`e` would be `A` or `B`", note: use `try` with one
       clause per type).
     - Bare `raise` in the block re-raises the caught error.
  2. **RHS is `T | None` and can't raise**: as today; `except:` only, no name.
- The block **must leave the function** (`return` or `raise`), as today —
  update the note to "end it with a `return` or a `raise`". No fallback value
  form.
- RHS neither raises nor is optional: error (reworded, §4).
- Typical conversion idiom: `n = parse_int(s) except: raise ConfigError.NotANumber(s)`
  and `cfg = load(path) except e: raise AppError.Config(e)`.

### 1.7 `main`
- `def main() -> None raises E:` is an error at the `raises` clause:
  "`main` can't raise". A failing call or `raise` that would escape `main` is an
  error at the site with a main-specific message (§4). There is no uncaught-error
  runtime path at all; runtime traps stay separate (exit 101).

### 1.8 Lowering / ABI (codegen)
- One crate-root Rust enum for the whole program:
  `#[derive(Clone)] pub(crate) enum __Raised { E0(<rust type of error type 0>), E1(..), ... }`,
  one variant per error type the checker saw in any `raises` clause or `raise`
  (`typed.error_types`, ordered by `DefId`). Emit it in `program()` before
  `fn main`. Because every fallible function shares this one error type, subset
  relations (impl ⊆ contract, callee ⊆ caller) need **no conversions**.
- A function with a non-empty effective `raises` set returns
  `::std::result::Result<Ret, crate::__Raised>`; every `return x` becomes
  `return ::std::result::Result::Ok(x)` (including `return;` / the
  fall-off-the-end and `'__tail` loop `return;` of `-> None` functions →
  `Ok(())`). Functions without `raises` are unchanged (no cost for existing code).
- **Propagation target stack** in the generator: innermost first, either
  `Return` (function boundary) or `Break(label)` (a `try` body or one-line
  `except` RHS). `propagate(e)` emits `return ::std::result::Result::Err(e)` or
  `break '<label> ::std::result::Result::Err(e)`.
- Failing call: `match <call> { ::std::result::Result::Ok(__v) => __v, ::std::result::Result::Err(__e) => <propagate(__e)> }`
  — an expression, so it works in any expression position. Labeled-block
  `break` with value is stable Rust (≥1.65) and may cross `if`/`match`/`loop`
  but **not closures**: see comprehensions.
- `raise v`: `{ let __e = crate::__Raised::Ek(<v>); <propagate(__e)>; }`.
- `try` statement:
  ```rust
  let __rN: ::std::result::Result<(), crate::__Raised> = '__tryN: {
      <body stmts>            // failing calls/raises inside propagate to Break('__tryN)
      ::std::result::Result::Ok(())
  };
  if let ::std::result::Result::Err(__cN) = __rN {
      match &__cN {
          crate::__Raised::Ek(__v) => match <scrutinee for __v> {
              <arms: the clause alternatives applying to type k, with guards, bodies>
              _ => { <propagate(__cN.clone())> }   // residual: pass up
          },
          ...
          _ => { <propagate(__cN.clone())> }
      }
  }
  ```
  Handler bodies are emitted **after** popping `'__tryN` from the target stack,
  so their failures go to the enclosing target. A bare `raise` in a handler
  propagates `__cN.clone()` (keep a stack of "current caught" variable names).
  Refactor `match_stmt`/`pat_code` so they can be driven with a precomputed
  scrutinee string and a list of (TPat, guard, body) arms plus a fallback arm;
  don't duplicate the pattern compiler. An or-pattern clause spanning two types
  is emitted in both types' inner matches (duplicate body is fine).
- One-line `except` on a raising RHS:
  `match '__tN: { ::std::result::Result::<T, crate::__Raised>::Ok(<rhs with Break('__tN)>) } { Ok(__v) => __v, Err(__cN) => { <bind e: match __cN { crate::__Raised::Ek(x) => x, _ => unreachable!() }> <block> } }`.
- **Comprehensions** that contain a failing call anywhere inside (including in a
  nested comprehension) are lowered as loops in a block expression, no closures:
  `{ let mut __out = ::std::vec::Vec::new(); for v in IntoIterator::into_iter(iter) { if !(filter) { continue; } ... __out.push(elem); } ::ouro_rt::List::from_vec(__out) }`
  (all nested comprehensions inside it too). Comprehensions without failing
  calls keep the iterator-chain lowering. Add a `debug_assert!`/comment at every
  place that wraps user expressions in a Rust closure that no failing call is
  inside.
- **Contract values**: hook field type is `fn(..) -> Result<R, crate::__Raised>`
  when the contract hook's set is non-empty. When an implementation's hook is
  infallible but the contract's is fallible, `impl_decl` emits an adapter
  closure `|__t, a..| ::std::result::Result::Ok(j(__t, a..))` (same pattern as
  the existing generic-conversion adapter; combine both when needed: `conv`
  applies inside the `Ok`/`map`).
- Relation to runtime panics: unchanged; `__Raised` never reaches `run_main`
  because `main` can't raise.

### 1.9 `Result`, `Ok`, `Err`, `?` are removed
- Delete `enum Result` from `prelude.ouro` (keep the prelude file/mechanism,
  now just its header comment; removing the mechanism is optional and not
  required). Delete `prelude_ctor`'s `Ok`/`Err` special case, `prelude_result`,
  `ExceptKind::Result`, the "a `Result` may be an `Err`" note.
- Unknown-name diagnostics with the Ouro way (only when the name doesn't
  otherwise resolve — a user may still name their own variant `Ok`):
  - type `Result[...]`: "`Result` doesn't exist in Ouro", note "declare what a
    function can raise: `def f(...) -> T raises E:`".
  - expression `Ok(...)`/`Ok`: "`Ok` doesn't exist in Ouro", note "return the
    value itself: `return x`".
  - expression `Err(...)`: "`Err` doesn't exist in Ouro", note "raise the error:
    `raise e`".
  - pattern `Ok(...)`/`Err(...)` that isn't a case of the scrutinee's type: add
    note "`Ok` and `Err` don't exist in Ouro; handle errors with `try`/`except`".
- **Single cut-over, no compatibility layer**: every `.ouro` file (examples,
  fixtures, fmt tests, guide code blocks, Rust unit-test sources, nvim tests)
  moves in this ticket. Outcomes kept as data go in the user's own enum/record.

### 1.10 Keywords
- `try`, `except`, `raise`, `raises` become real keywords (`TokenKind::Try`,
  `Except`, `Raise`, `Raises`; remove them from `RESERVED`; `raises` is new and
  hard-reserved). `finally` stays reserved with a new message. Update
  `starts_statement_only` accordingly (`try`, `raise` start statements;
  `except` starts a clause line; `raises` does not start a line).

### 1.11 Scope
In this ticket: language + checker + codegen + formatter + LSP (hover/
signature shows `raises`; nav/unused/resolve walk the new nodes) + tree-sitter
grammar/highlights/corpus + nvim tests + migration of all `.ouro` + docs
(decisions, guide, architecture, v1, example READMEs) + catalog signatures
(`-> PostingCatalog[S] raises DuplicateRuleId` etc.).
Deferred to new tickets (created by the design lead):
- **OURO-3** (created) Editor: highlight calls that can raise (LSP semantic tokens / a
  "can raise E" hover on call sites, nvim highlight group). Needs new LSP
  capability; not needed for correctness.
- **OURO-4** (created) Contract hooks with their own error type (Mojo's `raises
  Self.ErrorType`) and generic error types.

---

## 2. Grammar changes (EBNF-ish)

```
def_header   := 'def' NAME type_params? '(' params ')' '->' type ('raises' raises_list)? ':'
raises_list  := type ('|' type)*          # parse with the type parser; a Union is flattened
raise_stmt   := 'raise' expr?             # simple statement
try_stmt     := 'try' ':' block except_arm+
except_arm   := 'except' (pattern ('if' expr)?)? ':' (block | simple_stmt NEWLINE)
let_except   := (unchanged) binding 'except' NAME? ':' (block | simple_stmt)
```
Note `-> int | None raises E` — the return-type union ends at `raises`.
Hook declarations without a body (`def entries(source: Source) -> list[Entry] raises E`)
take the same clause. Formatter: keep `raises ...` on the same line as
`-> Ret`; when a header is too long, break the parameter list as today.

AST (`syntax/ast.rs`):
- `Decl.raises: Option<Raises>` with `pub struct Raises { types: Vec<TypeExpr>, span: Span /* from keyword */ }`.
- `StmtKind::Raise(Option<Expr>)`.
- `StmtKind::Try { body: Block, arms: Vec<ExceptArm>, try_span: Span }`,
  `pub struct ExceptArm { pattern: Option<Pattern> /* None = bare except */, guard: Option<Expr>, body: Block, span: Span }`.
- The existing `Except` (one-liner) is unchanged.

---

## 3. Checker design (sema)

Data added to `Typed` / `FuncSig` (names are suggestions):
- `FuncSig.raises: Vec<DefId>`, `FuncSig.raises_span: Option<Span>`,
  `FuncSig.raises_inherited: bool`. Fill in the signature pass (where `ret` is
  lowered); validate each type (§1.1). For posting hooks with omitted
  signatures copy the contract hook's set and set `raises_inherited`.
- `Typed.error_types: Vec<DefId>` — sorted, deduped; every error type used in
  any `raises` or `raise`. Codegen variant index = position.
- `Typed.raising_calls: HashMap<Span, Vec<DefId>>` — call expression span →
  the callee's set (non-empty only). Use the contract hook sig for calls through
  a contract value, the impl's own sig for `X.hook(...)`, method sig for
  methods.
- `Typed.raises_at: HashMap<Span, DefId>` — `raise v` statement → type.
- `Typed.tries: HashMap<Span, TryInfo>` — per try: for each arm, the list of
  `(DefId, TPat)` alternatives it applies to and binding info.
- `ExceptKind::Raised { types: Vec<DefId>, binding: Option<DefId> }` replaces
  `ExceptKind::Result`.
- `Typed.loop_comps: HashSet<Span>` — comprehensions to lower as loops.

Checker state: a **catch-frame stack** per function. A frame is a `try` body
or a one-line `except` RHS; it collects `(DefId, site Span, callee text)`.
`note_raise(types, site)` pushes into the innermost frame or, if none, checks
against the function's set (error at site if undeclared; mark declared types
as used). Closing a `try` frame: resolve arm patterns against the collected
set R, compute coverage, push residual (type, original sites, partial-coverage
note) to the next frame / boundary, then check handler bodies with the frame
already popped (and a "current caught set" for bare `raise`). Closing a
one-liner frame: everything is caught; record `ExceptKind::Raised`.
At function end: report each declared-but-unused type (unless exempt).
Contract checks: in the implementation check, compare impl hook sets to
contract hook sets.
Top-level value initializers: any failing call → error (§4 C21).
`flow.rs`: `Raise` → `Exits`; `Try` per §1.5; the `unreachable` helper names
"this `raise` always leaves the function". `unused.rs`, `resolve.rs`,
`lsp/nav.rs`, `fmt` all need to walk `Try`/`Raise`/`ExceptArm` (exhaustive
`match`es will point you to every site). The resolver opens a scope per try
body and per handler (pattern bindings live in the handler).
Enum type-name patterns in `except`: make sure the resolver doesn't reject a
capitalized type name in pattern position before the checker sees it.

---

## 4. Diagnostics (exact wording; fixture snapshots must match)

Parser:
- P1 `finally`: "`finally` doesn't exist in Ouro; errors return early instead of unwinding, so there is nothing to clean up on the way out"
- P2 `else:` after `except` arms: "`try` has no `else` in Ouro", note "put that code at the end of the `try` block"
- P3 `try:` with no `except`: "`try` needs at least one `except` clause"
- P4 `raise X from Y`: "`raise ... from` isn't supported", note "put the cause in a field of the error"
- P5 `except` not after a binding and not in a `try`: keep the existing
  "`except` can only follow a binding: `x = expr except: ...`" and add a note
  "or put the code that can fail in a `try:` block".
- Remove the old reserved messages for `try`/`except`/`raise`.

Checker (`C*`; `{T}` = type name as written, lists render "`A` and `B`" / "`A`, `B` and `C`"):
- C1 non-error type in `raises` or `raise`: "`{T}` can't be raised"; label "this is `{T}`"; note "an error is a value of a `record` or `enum` type you declare, for example a `record ParseError` with a `message: str` field"
- C2 generic: "`{T}` can't be raised"; note "error types can't take type parameters yet"
- C3 "`{T}` is listed twice in `raises`"
- C4 `property ... raises`: "a property can't raise"; note "make it a method: `def name(self) -> T raises E:`"
- C5 `main` with `raises`: "`main` can't raise"; label on the clause "remove this"; note "there is nothing above `main` to handle an error; catch it inside `main` with `try`/`except`"
- C6 call raises undeclared type(s): "`{callee}` can raise `{T}`, which `{f}` doesn't declare"; primary label "this call can raise `{T}`"; label on `{f}`'s name "`{f}` is declared here"; note "add `raises {T}` to `{f}`, or handle it with `try`/`except`". `{callee}` is the callee as written (`parse`, `rule.entries`, `inv.total`). Several types in one diagnostic (`raises A | B` in the note).
- C6m same in `main`: "`{callee}` can raise `{T}`, which `main` can't pass on"; note "handle it here with `try`/`except`, or `x = {callee}(...) except e: ...`"
- C7 `raise` of undeclared type: "`{f}` doesn't declare `raises {T}`"; label "this raises `{T}`"; note as C6. In `main`: "`main` can't raise"; label "this raises `{T}`"; note "handle the problem here instead, for example print it and `return`"
- C8 extra note when the type was partially handled by a `try`: "the `except` clauses at line {n} handle only some `{T}` values: `{missing}` isn't handled"
- C9 unused: "`{f}` declares `raises {T}`, but nothing in it raises `{T}`"; label on that type "remove it from `raises`"
- C10 bare `raise` outside a handler: "a bare `raise` only works inside an `except` block"; note "it raises the error being handled again; elsewhere, write `raise <error>`"
- C11 "nothing in this `try` can raise"; label on `try` "no call or `raise` in this block can fail"; note "remove the `try`"
- C12 "`{T}` is never raised in this `try`"; note "this `try` can raise {list}"
- C13 "no error raised in this `try` has a case `{V}`"; note "this `try` can raise {list}"
- C14 "`{V}` is a case of both `{A}` and `{B}`"; note "catch the type and `match` inside: `except {A} as e:`"
- C15 "this `except` can never run"; label "every error it would catch is handled by the clauses above"; note "remove it, or move it above the clause that handles those errors"
- C16 "`{e}` would be `{A}` or `{B}`; a name can hold only one type"; note "write one clause per type: `except {A} as {e}:`"
- C17 bad except pattern: "an `except` pattern must match an error: a type, one of its cases, or `_`" (tuple: note "to catch several types, write `except A | B:`")
- C18 one-liner on a value that can't fail (rewording of today's): "`except` needs a call that can raise or a `T | None`, but this is `{T}`"; label "this is `{T}`, which can't fail"; note "`except` handles the errors of a call that can raise, or the `None` of a `T | None`"
- C19 one-liner block falls through: keep "the `except` block must leave the function"; note "end it with a `return` or a `raise`; after an `except`, the name holds the success value, so the failure case must not continue"
- C20 impl raises more than contract: "`{X}.{hook}` can raise `{T}`, which `{C}.{hook}` doesn't declare"; label "`{C}.{hook}` is declared here"; note "an implementation can raise only what its contract's hook declares"
- C21 top-level value: "a top-level value can't call `{callee}`, which can raise `{T}`"; note "compute it in a function that declares `raises {T}`, or handle the error there"
- C22 `except name:` on optional (unchanged), `except` named on a raising RHS with several types → C16.
- R1–R4: `Result`/`Ok`/`Err` messages from §1.9.

---

## 5. Implementation phases (commit after each; `cargo test` green at each)

Export `CARGO_BUILD_JOBS=2`. Run `cargo test`, `cargo clippy --all-targets -- -D warnings`,
`cargo fmt --check` at the end of each phase.

**Phase 1 — syntax.** Lexer keywords (§1.10); AST (§2); parser for `raises`,
`raise`, `try`/`except` arms, P1–P5; parser unit tests. Formatter support +
`tests/fmt/errors.in.ouro`/`errors.out.ouro` (headers with `raises`, long
headers, `try`/`except` with guards, or-patterns, `as`, one-line arms, `raise`,
bare `raise`). Resolver/unused/flow/nav walk the new nodes. Until Phase 2 lands, the checker
may accept the new nodes without checking them, but must not crash. Tree-sitter: grammar (`raises` clause,
`try_statement`, `except_arm`, `raise_statement`), `queries/highlights.scm`
(`try` `except` `raise` `raises` as exception keywords), folds/indents for
`try`/`except`, a corpus file under `editors/tree-sitter-ouro/test/corpus/`,
`tree-sitter generate` (commit generated files). Result still exists.

**Phase 2 — checker.** Everything in §1.1–1.7 and §3, C1–C22, with unit tests in
`check.rs` (pass and fail snippets for each rule). `Result` still exists
alongside, untouched. `FuncSig` display (LSP hover/signature help in
`lsp/nav.rs::signature` and the `def ...` hover) shows `-> T raises A | B`.

**Phase 3 — codegen.** §1.8. Add the pass fixtures (§7) with `.stdout`; they
must build and run. Check the generated Rust compiles for: fallible generic
functions, fallible `-> None` with tail loops, fallible record methods,
contract hooks fallible/infallible mixes including a generic contract (the
`conv` adapter path), comprehensions with failing calls (nested `for`, `if`
filter), failing calls inside f-strings and conditional expressions.

**Phase 4 — cut-over migration + removal.** Migrate every `.ouro` file (list:
`grep -rlE '\bResult\b|\bOk\(|\bErr\(' --include='*.ouro' .` minus target dirs —
examples/{calc,grades,ledger,maze,orders,parse,payroll,report,todo},
tests/fixtures/pass (catalog_duplicate_id, catalog_isolation, enum_lifecycle,
posting_basic, posting_two_rules, result_except), tests/fixtures/fail
(cascade_* ×5, except_not_fallible, generic_cannot_infer,
missing_except_parse_int, posting_* ×6, result_discarded,
rt_113_generic_field_unresolved_param), tests/fmt/except.{in,out}.ouro), plus
`Result` snippets embedded in Rust tests (`sema/check.rs` ~12, `lsp/nav.rs`,
`compiler/tests/lsp.rs`, others found by grep) and
`editors/nvim/test/check.lua:139` (`return Ok(a // b)` capture → use another
constructor). Rules:
- `-> Result[T, E]` → `-> T raises E`; `return Ok(x)` → `return x`;
  `return Err(e)` → `raise e`.
- `x = f() except e: return Err(e)` → `x = f()` (automatic propagation).
- `x = f() except e: return Err(g(e))` → `x = f() except e: raise g(e)`.
- `match f(): case Ok(v): A case Err(e): B` → `try:` with the success code
  inside and `except e:` (or per-case clauses) for B.
- `Result[T, str]` (maze, result_except, guide) → a declared record such as
  `record MazeError: message: str`; outputs must stay byte-identical.
- A `Result` passed as a value (`examples/orders/main.ouro::step`) → restructure
  (e.g. one small function per transition using `try`, or the user's own
  `enum Attempt`); keep `expected.stdout` identical.
- Catalog builders: `-> PostingCatalog[S] raises DuplicateRuleId`,
  `-> PricingCatalog raises DuplicateRuleId`, `-> DeductionCatalog raises DuplicateRuleId`.
- `result_discarded` fail fixture is deleted (the concept is gone);
  `result_except` pass fixture becomes `errors_basic`-style content with the same
  stdout, or is deleted if fully covered by the new fixtures.
- Examples' `expected.stdout` should not change. If one must, explain why in
  the commit message.
Then remove `Result`/`Ok`/`Err` (§1.9) and add R1–R4 with a fail fixture.
Update `guide.md` code blocks in the same commit (they are tested by
`compiler/tests/guide.rs` and `consistency.rs`).

**Phase 5 — editor/LSP polish.** nvim `check.lua` captures for the new keywords;
`dogfood.lua` budgets still pass for migrated examples; LSP go-to-definition
and hover work on except-pattern bindings and on error types in `raises`
(add `lsp/nav.rs` tests).

**Phase 6 — docs.** See §8.

---

## 6. Migration checklist of non-`.ouro` text
- `compiler/src/syntax/parser.rs` reserved messages for `try`/`except`/`raise`.
- `compiler/src/sema/check.rs` notes mentioning `Result` (`except_let`,
  `expr_stmt`, "unhandled `T | None`" note at ~2882 — keep, but make sure it
  doesn't mention `Result`).
- `compiler/src/lsp/builtins.rs`/hover text mentioning `Result`.
- `README.md` files of examples.

## 7. New fixtures

Pass (`tests/fixtures/pass/NAME.ouro` + `NAME.stdout`):
1. `errors_basic` — `raises`, `raise`, 3-level automatic propagation, `try` in
   `main` with variant patterns and a payload binding.
2. `errors_multi` — `raises A | B`; `try` catching some cases of A and all of B
   (`except B as e`), partially handled A propagating to a caller that declares
   it; bare `raise` re-raise; or-pattern across variants; guard.
3. `errors_except_binding` — one-liner `except e: raise Wrapped(e)`,
   `except:`/`except _:`, errors-take-precedence on a raising `-> int | None`
   (value stays optional, then a second `except:`), optional-only `except:`
   still works.
4. `errors_comprehension` — failing call in element, filter, and inner `for`
   iterable; an error mid-list propagates; nested comprehension.
5. `errors_in_expressions` — failing calls in f-strings, call args, conditional
   expression arms (only the evaluated arm raises), `and`/`or` short-circuit,
   `match` scrutinee, `replace(...)`.
6. `errors_tail_recursion` — fallible tail-recursive function at depth
   1_000_000 raising at the end (must not overflow the stack); a fallible
   function's self call in `return` inside a `try` is caught by that `try`.
7. `errors_contract/` (dir with `main.ouro`) — contract hook with `raises`, one
   implementation that raises, one that can't (adapter), a default hook,
   calls through a `list[Contract]` catalog and directly; a generic contract
   `C[T]` hook that raises.
8. `errors_methods` — fallible record method; smart constructor
   `def make(side: int) -> Square raises InvalidSide`.
9. `errors_none_return` — `-> None raises E` falling off the end, statement call
   of a fallible `-> None` function, early `return` in a `try` body.

Fail (`tests/fixtures/fail/NAME.ouro` + `NAME.stderr`), one rule each:
`raise_undeclared` (C7), `call_undeclared` (C6), `call_undeclared_two_types`
(C6 list form), `main_raises_clause` (C5), `main_unhandled_call` (C6m),
`main_raise` (C7 main), `raise_non_error_type` (C1, `raise "x"`),
`raises_builtin_type` (C1 in clause), `raises_generic_type` (C2),
`raises_listed_twice` (C3), `raises_unused` (C9), `property_raises` (C4),
`bare_raise_outside_except` (C10), `try_nothing_raises` (C11),
`except_type_never_raised` (C12), `except_no_such_case` (C13),
`except_ambiguous_case` (C14), `except_unreachable_clause` (C15),
`except_binding_two_types` (C16), `except_bad_pattern` (C17, tuple),
`except_not_fallible` (C18, updated snapshot), `except_block_falls` (C19),
`partial_handling_undeclared` (C6 + C8), `impl_raises_more/` (C20, dir),
`toplevel_value_calls_raising` (C21), `result_removed` (R1–R3 in one file),
`finally_not_supported` (P1), `try_else_not_supported` (P2),
`try_without_except` (P3), `raise_from` (P4).
fmt: `tests/fmt/errors.in.ouro` / `errors.out.ouro`; update `except.*`.
Tree-sitter corpus: `test/corpus/errors.txt`.

## 8. Docs to update (Phase 6)

`docs/decisions.md` — **needs amending** (the "Errors" section still
describes `Result`). Rewrite "Errors" as **Decided** with §1.1–1.9 condensed
(error types, `raises` exact + contract subset, `raise`/bare re-raise, no
marker at failing calls, `try`/`except` patterns/coverage/reachability,
no else/finally, one-liner semantics incl. errors-take-precedence, `main`
can't raise, lowering = early return through one shared error enum, no
unwinding, `Result`/`Ok`/`Err`/`?` removed, function types will carry
`raises` when they exist; later: contract hook error types, generic error
types). Also fix: Core principle "(`T | None`, `Result`)" → "(`T | None`,
`raises`)"; Numbers "(or `Result` for parsing)" → drop; Records "smart
constructors that return `Result`" → "that `raise`"; Enums "The only
exceptions are `Ok`, `Err`, and `None`" → "The only exception is `None`" and
drop the `Result` enum from the sample; Calls "`Ok(value)`" example → another
variant; "Decided overnight" catalog bullet → `raises DuplicateRuleId`.
`docs/guide.md` — replace "`Result`: failures as values" with "Errors:
`raises`, `raise`, `try`/`except`" (tested `ouro` blocks with `output`);
update the `except` section (both meanings, errors take precedence), the
"What's different from Python" row for `raise`/`try`/`except` (now: "typed
errors: a function lists what it can raise; no `finally`, no `else`, no
catching what isn't declared"), the payroll/catalog sentence, the
built-in-reference sentence about `Ok`/`Err`/`Result`.
`docs/architecture.md` — lines ~183, ~209, ~323–324 and a short "Errors
lowering" subsection (§1.8).
`docs/v1.md` line 13 — "Add `Result`" → "Add typed errors (`raises`)".
Example READMEs mentioning `Result`.
`docs/judgment-calls.md` — leave historical entries; no edit needed.

## 9. Done when

- [ ] `def f() -> T raises A | B:`, `raise e`, bare `raise`, `try`/`except` with
      patterns/guards, and the one-line `except` on raising calls all parse,
      format idempotently, check, compile and run as specified.
- [ ] Every rule in §1 has a pass or fail fixture; all diagnostics in §4 have
      snapshot coverage with the exact wording.
- [ ] `Result`, `Ok`, `Err` no longer exist; `grep -rnE '\bResult\[|\bOk\(|\bErr\('`
      over `*.ouro`, `docs/guide.md`, `docs/decisions.md` returns nothing
      except the R1–R3 fixture.
- [ ] All examples run with unchanged `expected.stdout` (or justified changes).
- [ ] Code without `raises` generates the same Rust as before (spot-check one
      example's generated code diff).
- [ ] Deep fallible tail recursion doesn't overflow; comprehensions with failing
      calls propagate errors.
- [ ] Tree-sitter grammar parses every pass fixture and example; corpus and
      nvim tests pass; highlights cover the new keywords.
- [ ] LSP hover shows `raises`; nav works on except bindings.
- [ ] decisions.md, guide.md, architecture.md, v1.md, READMEs updated.
- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings`,
      `cargo fmt --check` clean; `git status` clean; committed on `main`
      with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`
      (or the implementer's model line).
- [ ] `pgrep -af ouro-target` shows nothing left running.
