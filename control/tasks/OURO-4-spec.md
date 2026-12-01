# OURO-4 implementation spec: error type parameters (contract hooks with their own error type) and generic error types

Design lead: Opus. Implementer: Sonnet. Ticket: `tt issue show OURO-4`.
Follow-up created: **OURO-5** (open generic error types such as
`RuleFailed[E]` inside generic code; depends on OURO-4).
Repo: `/home/phil/repos/ouro`. Work and commit on `main` per Phil's tt
workflow (checkpoint commits per phase are fine; squash to one
`OURO-4: ...` commit before pushing; this spec file is committed with it).
This ticket **authorizes edits to `docs/`** (decisions.md, guide.md,
architecture.md). Every other rule in `control/IMPLEMENTER.md` applies:
diagnostics never mention Rust, `CARGO_BUILD_JOBS=2`, shared
`CARGO_TARGET_DIR=$HOME/repos/ouro-target` for generated programs,
`UPDATE_SNAPSHOTS=1 cargo test` to regenerate snapshots (review each by eye),
timeouts on everything, small reads, never print `parser.c`/`grammar.json`.

Guiding rule: **push the complexity into the compiler, not the user.**
Background: `control/tasks/OURO-1-spec.md` (§1.8 lowering), `docs/decisions.md`
"Errors" and "Contracts and implementations".

---

## 0. Where things stand (read before coding)

- Contracts are **value types**, not bounds (`the only bound that exists is
  Eq`). A catalog is `list[Greeter]`; a contract value is a Rust struct of
  `fn` pointers (`codegen/rust.rs::contract_decl`, `impl_decl`). Contracts
  can be generic (`contract PostingRule[Source]`), and an implementation
  names its arguments explicitly (`module X implements PostingRule[Invoice]`,
  stored in `ImplInfo.args`).
- Raises sets are **`Vec<DefId>`** everywhere: `FuncSig.raises`,
  `Raised.ty`, `Typed.error_types`, `raising_calls`, `raising_callees`,
  `raises_at`, `TryInfo.{types,arms,covered}`, the function context
  (`check.rs` ~707) and all of `sema/check/errors.rs`.
- `errors.rs::error_type_of` rejects any generic record/enum
  (`NotError::Generic` → "error types can't take type parameters yet").
- `note_call_raises` (`errors.rs` ~203) uses the callee's declared
  `sig.raises` **unsubstituted**. `hook_call` (`check/contracts.rs` ~616)
  computes `map = types[cid].instance(targs)` for params/ret but not raises.
  Generic call instantiations are in `typed.instances[call.span]`.
- Codegen: one crate enum `__Raised { E0(..), ... }` over `typed.error_types`;
  `raised_variant(DefId)`; `failing()` keys on `typed.raising_calls`;
  `generic_params()` emits `t_T: Clone + ::ouro_rt::Nullable` (+`PartialEq`).
  `Type::None` lowers to `()`.
- LSP: `lsp/nav.rs` hover "can raise ..." from `raising_callees`;
  `raising_callees()` feeds OURO-3 semantic tokens.

---

## 1. Decisions (normative)

### 1.1 A hook's own error type is a contract **type parameter** (not an associated type)

```ouro
contract Rule[Source, E]:
    id: str
    def check(source: Source) -> bool raises E
    def check_all(sources: list[Source]) -> int raises E | BadInput:   # mixing is fine
        ...

module Positive implements Rule[Order, OrderError]:
    id = "positive"
    def check(source: Order) -> bool raises OrderError:
        ...

module Always implements Rule[Order, None]:        # raises nothing
    id = "always"
    def check(source: Order) -> bool:
        return True
```

- Why a parameter and not Mojo's `Self.ErrorType`: Ouro contracts are values
  with dynamic dispatch (catalogs are `list[Rule[...]]`), not bounds on a
  static type. An associated type would vanish from `list[Rule]` and calls
  through a value could not say what they raise; the honest place for it is
  the contract value's type, which is exactly a type parameter. It reuses
  everything contracts and generics already have (declaration, explicit
  `implements C[...]` arguments, substitution) with no new syntax.
- **Error parameter (inferred, no new bound syntax).** A type parameter is an
  *error parameter* when it is a member of a `raises` clause of its
  declaration (a contract hook or a function), or appears at an
  error-parameter position of a type used in its declaration (a field,
  parameter or return type, e.g. `Rule[S, E]`'s second argument), computed
  as a fixpoint over contracts, records, enums and functions. The user never
  writes `E: Error`.
- **Binding it.** Explicit, like every other contract argument:
  `implements Rule[Order, OrderError]`. A contract value's type names it too:
  `list[Rule[Order, OrderError]]`. A catalog holds rules with one error
  type; rules that fail differently share the user's own enum.
- **Allowed arguments at an error position:** a closed error type (§1.5),
  `None` (meaning *raises nothing*: the parameter drops out of every set it
  is in), or an error parameter of the enclosing declaration. One type, not
  a union (`E1 | E2` is not a type in Ouro): wrap several in an enum.
  Anything else: error M1.
- **Mixing:** `raises E | BadInput` is fine. After substitution the set is
  deduplicated (`E := BadInput` gives `{BadInput}`; `E := None` gives
  `{BadInput}`).
- `posting` contracts keep "exactly one type parameter (the source type)";
  a contract with an error parameter can't be used with `posting`
  (unchanged message). Not needed by the examples.

### 1.2 Naming and catching it through generic code

Generic code names it as an ordinary type parameter:

```ouro
def count_passing[S, E](rule: Rule[S, E], xs: list[S]) -> int raises E:
    return len([x for x in xs if rule.check(x)])

def safe_count[S, E](rule: Rule[S, E], xs: list[S]) -> int:
    try:
        return count_passing(rule, xs)
    except _:
        return 0

def fail[E](e: E) -> None raises E:        # E is an error parameter: it is in `raises`
    raise e
```

- **Calls.** A call's raises set is the callee's declared set **substituted**:
  for a generic function with its inferred arguments
  (`typed.instances[call.span]`), for a hook call through a contract value
  with the value's contract arguments, for `Self.hook` inside a contract
  with the contract's own parameters (identity). A direct `X.hook(...)`
  still uses the implementation's own set. A call whose substituted set is
  empty is **not** a failing call (no `try` needed, not highlighted) even
  though its callee is fallible in general.
- **Opacity inside a generic body.** An error parameter `E` is an opaque
  error type, distinct from every other type (even ones it may be
  instantiated with). Its values can be propagated, caught, bound, stored,
  passed on and raised (`raise e` with `e: E`); they can't be constructed,
  matched on fields/cases, or printed.
- **Catching.** Patterns that apply to an error parameter `E`: `_` / bare
  `except:`, a lowercase name when `E` is the only uncovered type, the type
  pattern `E` (a capitalized pattern head that resolves to a type parameter
  in scope; only valid in `except`), `E as e`, `|` with other alternatives,
  and guards. Any such unguarded clause **fully covers** `E`; nothing covers
  it partially. A bare `raise` in the handler re-raises it.
- **Exact-set rule:** unchanged and checked on the generic body: `raises E`
  must be escapable in the body (a call whose substituted set contains `E`,
  or `raise e` with `e: E`). It is not rechecked per instantiation.
- **Concrete type vs parameter in one `try`.** If a concrete clause names a
  type that only an `E` might turn out to be, it is still "never raised in
  this `try`" (generic code can't know) — with an added note (M7). When a
  `try` handles both concrete types and error parameters, at run time a
  value is matched against the clauses for its concrete type first
  (`_` counts as one), and only a value none of them handles goes to the
  clauses for type parameters, in source order; then it passes up. This is
  sound: the checker already requires the concrete type's residue to be
  declared or caught further out.

### 1.3 Subset rule with parameters

- An implementation hook's set must be a subset of the contract hook's set
  **after substituting the implementation's `implements` arguments**, by
  type equality: `implements Rule[Order, OrderError]` with
  `check ... raises OrderError` is fine; `raises Other` is the existing error
  plus note M8. `implements Rule[Order, None]` allows only hooks that raise
  nothing (or fixed members such as `BadInput`).
- Type equality is structural on `Type` (`Problem[int] != Problem[str]`,
  `E != BadInput`).

### 1.4 Defaults and signature-omitted hooks

- Contract default hooks may declare `raises E` (and fixed types); they stay
  exempt from the exact-set rule. Inside, `Self.check(x)` raises `E`
  (the contract's parameter); the body is checked like a generic function
  body (opaque `E`).
- An implementation that doesn't override a default hook inherits its set
  substituted (so a direct `X.default_hook(...)` call of an inherited default
  is through the contract set substituted with `X`'s arguments).
- Signature-omitted (inherited) hook signatures get the contract hook's set
  **substituted** with the `implements` arguments; still exempt from the
  exact-set rule.

### 1.5 Generic error types

```ouro
record Problem[T]:
    value: T

def first(xs: list[int]) -> int raises Problem[int] | Problem[str]:
    ...

def main() -> None:
    try:
        print(first([]))
    except Problem[int](value=v):
        print(f"int problem {v}")
    except Problem[str] as p:
        print(p.value)
```

- A generic `record`/`enum` is an error type when every type argument is
  **closed** (mentions no type parameter): `Problem[int]`,
  `Problem[list[str] | None]`, `Problem[Point]`. `Problem[T]` with `T` a type
  parameter is rejected (M3) and deferred to **OURO-5**. No bounds on `T`
  (records/enums can't have bounds anyway). Error types still needn't be `Eq`.
- Each instantiation is a distinct member of a set: `raises Problem[int] |
  Problem[str]` is two types; `Problem[int] | Problem[int]` is "listed twice".
- **`except` patterns** may carry type arguments on the head name of a type
  pattern or record pattern: `except Problem[int]:`,
  `except Problem[int] as p:`, `except Problem[int](value=v):`. Only in
  `except` (in `match` the subject fixes them: M5).
- **Bare `except Problem:`** (no arguments, no sub-patterns, no `as`) catches
  every instantiation of `Problem` that reaches the `try`, each fully.
  With sub-patterns or `as`, a bare generic name needs exactly one
  instantiation reaching (else M4); with exactly one it works unannotated.
  A lowercase `except e:` follows the existing one-type rule (message shows
  `Problem[int]` and `Problem[str]`). Enum cases of a generic error enum
  follow the existing "`V` is a case of both `A` and `B`" rule.
- `Problem[int]` named in `except` but not reaching: existing "`Problem[int]`
  is never raised in this `try`".

### 1.6 Lowering

- **Sets become types.** `FuncSig.raises: Vec<Type>`, `Raised.ty: Type`,
  `Typed.error_types: Vec<Type>`, `raising_calls`/`raising_callees:
  HashMap<Span, Vec<Type>>`, `raises_at: HashMap<Span, Type>`,
  `TryInfo { types: Vec<Type>, arms: Vec<Vec<(Type, TPat)>>, covered: Vec<Type> }`.
  Members are `Type::Named(..)` with closed args or `Type::Param(..)`.
- **`typed.error_types`**: every *closed* error type that appears in a
  `raises` clause, a `raise`, an `except` type pattern, **or as the argument
  at an error-parameter position anywhere** (a lowered type such as
  `Rule[Order, OrderError]`, an `implements` argument, an inferred call
  argument), deduplicated, sorted by `(DefId, rendered type)`. `None` is
  never in it.
- **One trait** emitted next to `__Raised` (whenever the program has any
  fallible function or any error parameter; `__Raised` may then be empty):

  ```rust
  pub(crate) trait __Error: ::std::clone::Clone + Sized {
      fn raise(self) -> crate::__Raised;
      fn caught(r: &crate::__Raised) -> ::std::option::Option<Self>;
  }
  impl crate::__Error for <rust type k> {   // one per error_types[k]
      fn raise(self) -> crate::__Raised { crate::__Raised::Ek(self) }
      fn caught(r: &crate::__Raised) -> ::std::option::Option<Self> {
          match r { crate::__Raised::Ek(v) => ::std::option::Option::Some(v.clone()), _ => ::std::option::Option::None }
      }
  }
  impl crate::__Error for () {              // `None`: raises nothing
      fn raise(self) -> crate::__Raised { unreachable!() }
      fn caught(_: &crate::__Raised) -> ::std::option::Option<Self> { ::std::option::Option::None }
  }
  ```
  (`#[derive(Clone)] enum __Raised {}` with no variants is valid Rust; give
  `raise`'s `match` for an empty enum no arms if needed.)
- **Bounds.** `TypeParamInfo` gains `error: bool` (the §1.1 fixpoint).
  `generic_params(.., bounds=true)` adds `+ crate::__Error` for error
  params; every other place that writes param bounds (records/enums/default
  hooks/impl adapters) does the same. Contract structs already use every
  parameter through `&c_X<..>` in the fn-pointer types: no `PhantomData`.
- **ABI is decided by the declared set**, not the instance: a function or
  contract hook field whose declared set is non-empty (even just `{E}`)
  returns `Result<R, crate::__Raised>`, as today. `raise v` lowers to
  `<T as crate::__Error>::raise(v)` for any error type `T` (replaces
  `raised_variant` for raises; keep the variant match for concrete catches).
- **Silent calls.** New `typed.silent_calls: HashSet<Span>`: calls whose
  callee's Rust ABI is fallible but whose substituted set is empty
  (`E := None`). `failing()` lowers them to
  `match c { Ok(__v) => __v, Err(_) => unreachable!() }`. They are fine
  inside closures (comprehension fast path) since nothing propagates; update
  the closure `debug_assert!` to look only at `raising_calls`.
- **`try` with parameter clauses.** Concrete types: unchanged
  (`match &__cN { Ek(__v) => match .. { arms, _ => RESIDUAL }, .., _ => RESIDUAL }`).
  If the `try` has clauses for error parameters, `RESIDUAL` is a chain, in
  source order, over those clause alternatives:
  `if let Some(__p) = <t_E as crate::__Error>::caught(&__cN) { <bind / guard / body> } else if ... else { <propagate(__cN.clone())> }`
  (a guarded alternative whose guard fails falls to the next link). Without
  parameter clauses `RESIDUAL` is `propagate(__cN.clone())` as now. Emit the
  chain as a helper so it isn't duplicated textually more than necessary
  (duplication is acceptable, as with or-patterns).
- **One-line `x = e except err:`** where the single error type is a
  parameter: bind with `<t_E as crate::__Error>::caught(&__cN).unwrap()`.
  For a closed generic type, unchanged (`Ek(x) => x`).
- **Adapters** (`impl_decl`): `wrap_ok` is still decided by the declared
  sets (contract hook fallible, implementation infallible), which covers
  `implements Rule[_, None]`.
- Monomorphization is not needed: Ouro generics stay Rust generics; the
  trait carries the per-type injection, and every closed instantiation that
  can reach `__Error` is collected by the checker (above). Open
  instantiations are rejected (M3) until OURO-5.

### 1.7 Editor (OURO-3)

- `raising_callees` holds the **substituted** set. Inside a generic body
  `rule.check(x)` hovers "can raise `E`" and is highlighted; a call
  `count_passing(positive, xs)` shows "can raise `OrderError`";
  `count_passing(always, xs)` (`E := None`) is not highlighted and has no
  "can raise" line. `lsp/nav.rs::error_names` renders `Type`s with
  `Display` (`Problem[int]`, `E`). No new LSP capability.
- Tree-sitter: allow `type_arguments` after the name in
  `constructor_pattern` / bare capitalized patterns (needed for
  `except Problem[int]:`); add a corpus case; nvim highlighting unchanged.

---

## 2. Grammar

```
except_arm  := 'except' (pattern ('if' expr)?)? ':' ...         # unchanged
pattern head (in except only):
  ctor_pat  := NAME type_args? ('(' pat_args ')')?               # type_args = '[' type (',' type)* ']'
```
AST: `PatternKind::Ctor { name, targs: Option<Vec<TypeExpr>>, args }`
(`syntax/ast.rs`). Parser (`syntax/parser.rs::pattern` ~2644): after a
capitalized name, `[` starts type arguments (patterns never contain `[`
after a name today; list patterns start with `[` only at pattern start).
Formatter prints `Problem[int](value=v)` with no spaces. `raises` clauses
already parse type expressions, so `raises E` and `raises Problem[int]`
need no grammar change.

---

## 3. Diagnostics (exact wording)

- **M1** non-error argument at an error position, at the type argument's
  span (for an inferred call argument: at the argument expression):
  `error: \`int\` can't be raised`, primary label `` `E` is `int` here ``,
  note `` `Rule` raises its type parameter `E`, so `E` must be a `record` or `enum` you declare, or `None` to raise nothing ``
  (`Rule` → the function name for a function's parameter).
- **M3** open generic error type: `` error: `Problem[T]` can't be raised ``,
  note `the type arguments of an error type must be concrete types, as in \`Problem[int]\``.
  (Replaces "error types can't take type parameters yet".)
- **M4** `` error: `Problem` is raised here as `Problem[int]` and `Problem[str]` ``
  at the pattern head, note `say which one: \`except Problem[int] as p:\``
  (use the actual binding/pattern shape when easy; otherwise exactly this).
- **M5** `error: type arguments are written only in an \`except\` pattern`,
  note `in a \`match\`, the subject's type already fixes them`.
- **M7** on the existing "`` `X` is never raised in this `try` ``" when an
  error parameter reaches the `try`: extra note
  `` `E` may be `X` when this is called, but here it is only known as `E`; catch it with `except E:` ``.
- **M8** on the existing subset error when the contract hook's set mentions a
  parameter: extra note
  `` `Rule.check` raises `E`, and `Positive` implements `Rule[Order, OrderError]`, so it can raise only `OrderError` ``
  (with `None`: `...so it can raise nothing`).
- **M10** raising a type parameter that isn't an error parameter
  (`raise x` with `x: T`): `` error: `T` can't be raised ``, primary label
  `` this is `T` ``, note
  `a type parameter can be raised only when the signature lists it in \`raises\`, as in \`def f[T](x: T) -> None raises T:\``.
- Raising/catching/printing restrictions on opaque `E` reuse existing
  messages (field access on a type parameter, etc.).

---

## 4. Files to change

- `compiler/src/sema/types.rs`: helpers `is_closed(&Type)`, set
  substitution/dedup `subst_raises(&[Type], map) -> Vec<Type>` (drop
  `None`, dedup).
- `compiler/src/sema/check.rs`: `FuncSig.raises: Vec<Type>`;
  `TypeParamInfo.error`; error-parameter fixpoint (contracts first, from the
  AST raises clauses naming a contract parameter, then records/enums/
  functions); M1 check wherever a type with error-parameter positions is
  lowered and after generic call inference; record closed error args into
  `error_set` (now `BTreeSet`→ a `Vec<Type>` + sort, or `BTreeSet<(DefId,String,Type)>`);
  `Typed` field types (§1.6); `silent_calls`.
- `compiler/src/sema/check/errors.rs`: everything `DefId` → `Type`;
  `error_type_of` accepts closed generic instantiations and error params
  (M3, M10); `note_call_raises` substitutes (instances / hook map / impl
  args) and fills `silent_calls`; `check_hook_raises` substitutes + M8;
  `except_pattern`/`except_ctor` handle `Type::Param` (type pattern,
  binding, full coverage only), type args on pattern heads, bare generic
  names (all instantiations / M4); M7.
- `compiler/src/sema/check/contracts.rs`: `hook_call` passes the
  substitution for raises; inherited (omitted) hook signatures and inherited
  defaults get substituted sets.
- `compiler/src/sema/resolve.rs`: in `except` patterns, a capitalized head
  resolving to a type parameter is a type pattern; type args on pattern
  heads resolve as types; M5 for type args outside `except`.
- `compiler/src/sema/exhaust.rs`: an error-parameter row is covered only by
  wildcard/bind (treat `Type::Param` as a one-constructor opaque type).
- `compiler/src/syntax/{ast,parser}.rs`, `compiler/src/fmt/*`: §2.
- `compiler/src/codegen/rust.rs`: §1.6 (`__Error` trait + impls, bounds,
  `raise` via trait, `silent_calls`, `try` residual chain, one-line bind,
  `error_types` of `Type`).
- `compiler/src/lsp/nav.rs`: `error_names(&[Type])`.
- `editors/tree-sitter-ouro/grammar.js` (+ regenerate per its Makefile),
  `editors/tree-sitter-ouro/test/corpus/*`: §1.7.
- `compiler/src/sema/unused.rs`, `lsp` walkers: walk the new pattern `targs`
  (go-to-definition on `Problem` in `except Problem[int]`).

---

## 5. Phases (keep `cargo test` green after each; commit each)

1. **Refactor only:** raises sets and all `Typed` tables from `DefId` to
   `Type` (still only non-generic error types accepted). No behavior change;
   all snapshots identical.
2. **Generic error types (closed):** accept closed instantiations; M3;
   `error_types` of `Type`; codegen `__Raised` variants per instantiation;
   pattern type args (parser/AST/fmt/resolve/check/tree-sitter), bare
   generic name, M4, M5. Replace `fail/raises_generic_type` (see §6).
3. **Error parameters, checker:** fixpoint, M1, M10, substitution at calls
   and hooks, inherited sets, subset with substitution + M8, opaque
   catching/coverage, M7, `silent_calls`.
4. **Error parameters, codegen:** `__Error` trait, bounds, `raise` through
   the trait, silent calls, `try` residual chain, one-line bind, adapters.
5. **Editor:** substituted `raising_callees`, hover names, LSP test.
6. **Docs** (§7) and the guide example(s) run by `tests/guide.rs`.

---

## 6. Fixtures

Pass (`tests/fixtures/pass/`, each with `.stdout`):
- `errors_generic_type.ouro`: `record Problem[T]`, `enum Bad[T]` with a case;
  a function `raises Problem[int] | Problem[str]`; catches with
  `except Problem[int](value=v)`, `except Problem[str] as p`, a bare
  `except Problem:` catch-all, one with a single instantiation and an
  unannotated `except Problem(value=v)`, and a one-line
  `n = f() except e: raise Problem(value=...)`-style conversion.
- `errors_contract_param.ouro`: `contract Rule[S, E]` with a required hook
  `raises E`, a default hook `raises E | BadInput` calling `Self.check`;
  `module Positive implements Rule[int, OrderError]` (raises),
  `module Always implements Rule[int, None]` (raises nothing);
  generic `count_passing[S, E] ... raises E`; `safe_count` catching with
  `except _`; a generic re-raiser (`except E as e: raise e`) and one using a
  bare `raise`; a mixed `try` with `except BadInput:` and `except E:`;
  `main` calls `count_passing(Always, ...)` with **no** `try` (silent call)
  and `count_passing(Positive, ...)` inside `try`/`except OrderError`;
  a catalog `list[Rule[int, OrderError]]`.
- `errors_raise_param.ouro`: `def fail[E](e: E) -> None raises E`, called
  with a record and with an enum case; `fail(...)` value stored in a
  `list[E]` and re-raised from a generic function.

Fail (`tests/fixtures/fail/`, `.stderr` must contain these headlines/notes):
- `raises_generic_type` → **rename** to `raises_open_generic_type`:
  `def f[T](x: T) -> int raises Problem[T]` → M3
  "`Problem[T]` can't be raised" / "the type arguments of an error type must
  be concrete types, as in `Problem[int]`". (The old closed case now passes
  the type check and fails only the exact rule; delete the old fixture.)
- `error_param_not_error_type.ouro`: `module X implements Rule[int, int]` → M1.
- `error_param_inferred_not_error.ouro`: `fail(1)` → M1 at the argument
  ("`int` can't be raised", note naming `fail`).
- `impl_raises_more_param.ouro`: `implements Rule[int, OrderError]` with a hook
  `raises Other` → "`X.check` can raise `Other`, which `Rule.check` doesn't
  declare" + M8.
- `impl_raises_with_none.ouro`: `implements Rule[int, None]` with a hook
  `raises OrderError` → same headline + M8 "...so it can raise nothing".
- `except_concrete_in_generic.ouro`: generic body, only `E` reaches,
  `except OrderError:` → "`OrderError` is never raised in this `try`" + M7.
- `except_generic_ambiguous.ouro`: `Problem[int]` and `Problem[str]` reach,
  `except Problem as p:` → M4.
- `pattern_type_args_in_match.ouro`: `case Problem[int](value=v):` → M5.
- `raise_plain_type_param.ouro`: `def f[T](x: T) -> None: raise x` → M10.
- `generic_raises_unused.ouro`: `def f[S, E](r: Rule[S, E]) -> int raises E`
  whose body never calls a hook → "`f` declares `raises E`, but nothing in it
  raises `E`".
- `generic_call_undeclared.ouro`: `count_passing(Positive, xs)` in a
  function without `raises` → "`g` doesn't declare `raises OrderError`"
  (existing wording, substituted type).

Unit tests in `check.rs`/`errors.rs`: substitution dedup (`E | BadInput` with
`E := BadInput`), `E := None` empties the set, silent call recorded,
`Problem[int] | Problem[int]` "listed twice". LSP test (`compiler/tests/lsp.rs`):
hover over `rule.check` in a generic body says "can raise `E`", the
`Always` call has no semantic token. Tree-sitter corpus: `except Problem[int](value=v):`.

---

## 7. Docs

- `docs/decisions.md` "Errors": replace "non-generic" and "Later (OURO-4)"
  bullets with: error types may be generic when their arguments are concrete
  (`Problem[int]`; distinct per instantiation; `except Problem[int]`, bare
  `except Problem` catches every instantiation); error type parameters
  (inferred from `raises`, `None` means raises nothing, opaque in generic
  code, matched after concrete clauses); open instantiations deferred to
  OURO-5. Lowering bullet: `__Error` trait, ABI by declared set.
- `docs/decisions.md` "Contracts and implementations": a contract gives its
  hooks their own error type with a type parameter (`contract Rule[S, E]`,
  `raises E`), bound by `implements Rule[Order, OrderError]` (or `None`).
- `docs/guide.md` Errors section: drop "and not a generic type"; short
  paragraph + runnable example on generic error types. Contracts and
  catalogs section: a runnable example of `Rule[S, E]` with a generic engine
  and an infallible `None` implementation. Section 3 table unaffected.
- `docs/architecture.md` (~line 339): `error_types` are types (closed
  instantiations), the `__Error` trait, silent calls.

---

## 8. Deferred

- **OURO-5**: open generic error types (`Problem[T]`/`RuleFailed[E]` inside
  generic code or contract hooks). Needs Rust where-clauses
  (`c_RuleFailed<t_E>: crate::__Error`) and a checker fixpoint collecting
  closed instantiations reached through generic calls.
- `posting` contracts with an error parameter.
- Error-type unions as type arguments (`Rule[S, A | B]`): not planned.

---

## 9. Done when

- [ ] Phases 1–6 merged; `cargo test` green (fixtures, fmt, guide, lsp,
      editors, examples), `cargo clippy` clean as before.
- [ ] All pass fixtures in §6 run and print their `.stdout`; all fail
      fixtures match the wording in §3.
- [ ] `raises_generic_type` replaced by `raises_open_generic_type`; the
      "can't take type parameters yet" note no longer exists anywhere.
- [ ] A call with `E := None` needs no `try`, isn't highlighted, and lowers
      to the `unreachable!()` match.
- [ ] Generated Rust compiles for a program with error parameters but no
      concrete error types (empty `__Raised`).
- [ ] decisions.md, guide.md (runnable examples), architecture.md updated.
- [ ] One `OURO-4: ...` commit on `main` (including this spec), pushed; then
      a tt comment summarizing what shipped and the ticket marked done.
