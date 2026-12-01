# 023: Red team v1

Same job as `control/tasks/009-redteam-v0.md` (read its Do section and its
Result table so you don't repeat attacks), now against the v1 features:
records, newtypes, aliases, enums, `match`, generics, `Result`, `except`,
lists, tuples, comprehensions, modules/imports/`private`, top-level values,
`Date`, contracts, `module ... implements`, `posting`, catalogs, format
specs, `in`, `join`. Core thesis in `docs/decisions.md` "Core principle".

## Attack ideas (not a limit)

- Exhaustiveness holes: nested patterns, or-patterns with bindings, guards,
  list patterns `[a, *rest]` vs `[]`, tuples of enums, generic enums,
  `T | None` scrutinees, `bool` literals — anything that lets a non-matching
  value reach the generated `unreachable!()`.
- Narrowing through record fields + `replace`, through `match`, through
  `except`; optional flattening with generics (`first[int | None]`) —
  anything that reaches an `unwrap` on `None`.
- Generics: distinct newtypes unified, `T: Eq` bypassed (float inside a
  generic record compared with `==`), recursive generic enums, rustc
  rejecting generated generic code (missing `Clone`/`PartialEq` bounds,
  inference failures → ICE).
- Modules: name clashes between modules, `private` bypass via `replace`,
  patterns, `import x` dotted access, top-level value init order, cycles
  through functions, the hidden prelude.
- Contracts: implementation values compared, default hooks with `Self`,
  a `posting` whose hooks call each other, descriptors of generic sources.
- Lists: indexing at `i64` extremes, `range` with huge/negative bounds
  (memory: cap it), comprehension evaluation order with `print`,
  `max`/`min` on empty, `sum` overflow.
- Format specs vs Python; `Date.of` edge dates (Feb 29, year 1/9999).
- Wrong output vs `python3` wherever the program is also valid Python.

Every hole → a fixture named `rt_1NN_slug` plus a fix (or `known/` with a
reason if it needs a design decision; note it under Notes for controller).
Respect the machine limits in `IMPLEMENTER.md` (`timeout`, memory caps).

## Done when

A table of every attack, outcome and fixture in your Result; holes fixed
or parked; the standard "Done means" holds.

## Note from the controller

Task 022 (`in`, `join`, parenthesized imports) runs in parallel; don't
attack those until it lands (skip them, or `git merge mvp` later if it has).
Before finishing, `git merge mvp` and get the suite green on the merged
result. File-number fixtures `rt_1NN_*` so they don't clash with 009's.

## Result

Seven real holes, all fixed with fixtures; one false-positive family parked in
`known/`. Everything else held. Merged `mvp` (task 022 landed: `in`, `join`,
parenthesized imports) and attacked those too; `cargo test`, clippy and
`fmt --check` are green on the merged result, examples included.

### What changed

- **Private field named in a pattern** (`checker`, `payload_patterns` caller):
  `case Account(balance=5)` outside the declaring file matched on a private
  field. Now "`balance` is a private field of `Account`".
- **Top-level value cycles through members** (`resolve::value_cycle_diagnostics`,
  `check::member_value_cycles`): the resolver only followed names, so
  `V = R(n=1).get()` with `get` reading `V` (also properties, `module`
  hooks, and default hooks calling `Self.hook`) built, then died at runtime
  with a stack overflow. The type checker now adds method/property/hook
  edges (a hook called through a contract value counts as every
  implementation of it) and reports the same "defined in terms of itself".
- **Nested optionals in generics** (`Type::collapses`, `check::nested_optionals`,
  call-site check): `T | None` at `T = int | None` is flattened by the
  checker but not by the generated code, so `P[int | None]` with
  `first: T | None`, `def g[T](a: T, xs: list[T | None])`, a generic enum
  field `T | None`, a tuple/list result `tuple[T | None, int]`, and a
  contract hook `x: T | None` at `C[int | None]` all made rustc reject the
  generated code. They are now compile errors at the Ouro source ("would
  hold an optional inside an optional"). Only a generic function's own
  `-> T | None` result remains allowed (call sites already `.flatten()`).
- **Unresolved parameters leaked into nested hints** (`Infer::hint`):
  in `W(c=Ok(1))` with `c: Result[T, U]` the outer call's unresolved `U`
  was used as a guess for `Ok`'s `E`, so nothing was ever "unknown" and the
  program built and hit a rustc error. Unresolved parameters are now unknown
  in a hint, and the usual "can't tell what type" error appears.
- **`replace` on a generic record** rejected every valid call ("expected
  `T`, found `T`"): the record's fields weren't instantiated at its type
  arguments.
- Messages: `from a import X` / `from b import X` said "already already
  imported"; a generic record declared `implements Eq` used with a non-`Eq`
  argument said "doesn't implement `Eq`; declare it as ... implements Eq".

### How to see it

`cargo test` runs the fixtures below. Pass fixture: `rt_111_generic_replace`.
Fail fixtures (snapshots): `rt_101` (private pattern), `rt_102`-`rt_104`
(value cycles), `rt_105` (generic Eq note), `rt_106` (import twice),
`rt_107`-`rt_110`, `rt_112` (nested optionals), `rt_113` (unresolved
parameter). `tests/fixtures/known/rt_114_generic_call_in_record_field.ouro`
is parked (below).

### Attacks

| # | Attack | Outcome | Fixture |
|---|---|---|---|
| 1 | Exhaustiveness: nested enum patterns, or-patterns with bindings, guards (never count), list patterns (`[]`/`[_]`/`[0,_]`/`[_,0]`/`[_,_]`/`[_,_,_,*_]`), tuples of enums and bools, `T \| None` scrutinees, `Result[T \| None, E]`, `bool` literals, newtype scrutinee, single-variant enum, `A \| A` | Every non-exhaustive program rejected, every exhaustive one runs right. Guard evaluation order and scrutinee evaluated once match Python. | none |
| 2 | Narrowing through record fields + `replace`, rebinding, `match`, `except`, `first[int \| None]`, nested `Result[int \| None, _]` | Sound. Narrowed field lost after `replace`; rebinding banned. | none |
| 3 | Narrowing in generic records (`P[int \| None]`) | Rejected correctly after fix 4 below; before, ICE. | `rt_107` |
| 4 | Generic `T \| None` at optional `T` (record field, param, tuple/list result, enum field, contract hook) | rustc rejected generated code (ICE). **Fixed**. | `rt_107`-`rt_110`, `rt_112` |
| 5 | Distinct newtypes unified, `T: Eq` with float in generic record, nested lists/tuples/optionals of floats, `Box[float]`, newtype over float | All rejected. The message for a generic record that is declared `Eq` was wrong. **Fixed** the wording. | `rt_105` |
| 6 | Recursive generic enums, generic records of records, `Wrapper[T, U]` mixes, generic `except`/`match`/comprehension | Run correctly (one inference limitation parked, see notes). | none |
| 7 | Unresolved type parameter smuggled through a nested generic call | Built, rustc rejected it. **Fixed** (`Infer::hint`). | `rt_113` |
| 8 | `replace` on a generic record | Rejected valid programs. **Fixed**. | `rt_111` |
| 9 | Modules: same names in two modules, import clash, local shadows module/builtin/prelude name, `Ok = 3`, a user `Result2` with `Ok`/`Err`, modules named `std`/`core`/`crate`/`ouro_rt` | OK. | none |
| 10 | `private`: construct, `replace`, positional and named patterns, `.field`, dotted `import x` access, `from m import private`, private method, generic `Box[T]` | One hole: a named pattern. **Fixed**. | `rt_101` |
| 11 | Top-level value init order, laziness, cycles (direct, via function, via comprehension) | Init is lazy and dependency-ordered; overflow and divide-by-zero trap in the value. Direct and function cycles rejected. | none |
| 12 | Top-level value cycles through methods, properties, `module` hooks, default hooks | Built and overflowed the stack at runtime. **Fixed**. | `rt_102`-`rt_104` |
| 13 | Contracts: `==` on implementations, mutually recursive default hooks, wrong `T` for a generic rule, rules in records and lists, `C[int \| None]`, `Self.hook` | Rejected or correct. (`C[int \| None]` with `T \| None` hook was an ICE, see 4.) Mutual recursion overflows the stack, as accepted. | `rt_112` |
| 14 | `posting` on `int`, `Box[int]`, `Invoice \| None`; hooks calling other rules; a hook using its own `.descriptor`; descriptor bound at top level | Correct. | none |
| 15 | Lists: negative / huge index, `range` with `i64::MIN..MAX` (memory capped), `max`/`min` of empty, `sum` overflow, comprehension order with `print` | Correct; huge ranges give the OOM message; overflow traps. | none |
| 16 | Format specs vs Python: 201 accepted spec/value pairs (`<`, `>`, `0`, widths to 100, `,`, `i64::MIN`, unicode strings) | Identical to Python. 299 more are rejected by design. | none |
| 17 | `Date.of` edges: year 0, 1, 9999, 10000, Feb 29 in 1900/2000/2100, Apr 31, `i64` extremes | Same as `datetime.date`. | none |
| 18 | f-string parsing: `:` inside quoted strings, `{{ }}`, conditional expressions, escapes, `{x:>{n}}` | Correct or rejected. | none |
| 19 | Float `sum`/`max`/`min` with NaN, `-0.0`, overflow, vs Python 3.14 | Identical (including compensated `sum`). | none |
| 20 | Names: types called `Option`, `Vec`, `String`, `Box`, `Rc`, `Clone`, `Debug`, variants `Vec`, `Self_`, `Default`, `Drop`, 30 keyword-like field names | All build and run. | none |
| 21 | Newtypes (of newtype, of list), aliases, recursive alias/newtype/record, mutually recursive records, 1-tuples, nested tuple patterns | Correct or rejected with an Ouro message. | none |
| 22 | Differential vs `python3`: 40 random programs of 40 statements (int ops, `//`, `%`, comprehensions with filters and nested `for`, list `+`, `sum`/`len`, `match` with list patterns and guards) | Identical. | none |
| 23 | Mutation fuzz: 1500 mutants of the pass fixtures through `check`; 90 that still check through `run` | No panic, no ICE, no non-Ouro failure. | none |
| 24 | `in` / `not in`, `join` (after merging `mvp`): precedence, evaluation order, `None in`, non-`Eq` element, non-list, 100k-element join, unicode | Correct. | none |
| 25 | Deep recursive data: 10M-link `Neg` chain, 30M-node list built and dropped | Build and traversal fine; dropping 30M nodes overflows the stack in the destructor, with the Ouro stack-overflow message (see notes). | none |
| 26 | Recursion without a base case, deep drop | See 25; stack overflow message. | none |

### Judgment calls

- A nested optional in a generic is rejected, not supported. Supporting it
  means conversions at every boundary between generic and concrete code,
  which is a larger change than the checker restriction; the language
  decision is in the notes.
- The member-cycle check treats a hook called through a contract value as
  any implementation of it. That can reject a program whose hooks only
  reach a value they never call at runtime; it can't accept a real cycle.

## Notes for controller

- **Decision needed: nested optionals in generics (fixed by rejecting).**
  `decisions.md` says `(T | None) | None` flattens, including through a
  generic `T`. That holds for results (`first[int | None]`), but a generic
  *field*, *parameter* or nested result at an optional `T` was always an
  ICE. They are now errors. If they should be accepted, codegen needs to
  convert between `Option<Option<T>>` and the flattened value on construct,
  read, pattern and call.
- **Known (`known/rt_114`)**: a generic call nested in a generic record
  field, `W(a=[], b=ins(Tree.Leaf, 1))`, says it "can't tell what type `T`
  is in `Tree.Leaf`" even though `1` determines it. The same call at
  statement level works. Inference is order-dependent in the field context.
- **Generic inference** also rejects `T.R(1, None)` for `T[int | None]`
  (an `int` and a `None` argument for one `T`), though the annotation says
  `int | None`. Annotation hints should win when the arguments fit.
- **Narrowing across or-of-cases**: after `case Err(None):`, `case Err(e):`
  still has `e: int | None`; after `case (None, None)` / `case (None, y)`
  the remaining `x` is still optional. Sound, but forces redundant checks.
- **Diagnostics**: `p == q` between two different records both named `Point`
  (in two modules) says "can't compare `Point` with `Point`".
- **Drop recursion**: a program that builds a 30M-node linked list and
  drops it dies with the stack-overflow message even though it has no
  recursion of its own. A custom iterative `Drop`, or an explicit decision
  that it is "stack exhaustion", would close it.
- Matching `Err(None)` then `Err(e)` and friends are fine; `xs[-1]` is
  `None` (negative indexes are out of range), unlike Python.
