# 026: Optional flattening through generics, and inference fixes

From the v1 red team (`control/tasks/023-redteam-v1.md`, Notes for
controller). Read `docs/decisions.md` (Types: "Optionals flatten ...
including when a generic `T` is itself optional") and
`docs/architecture.md` ("Flattening and generics").

1. **Tier A — build what the docs specify.** Today a generic *field*,
   *parameter*, enum payload, tuple/list element or contract hook of type
   `T | None` instantiated at an optional `T` is rejected ("would hold an
   optional inside an optional", fixtures `rt_107`–`rt_110`, `rt_112`). The
   docs say these flatten. Make them work: the checker already flattens;
   codegen must convert between the generic representation
   (`Option<Option<T>>` inside generic code) and the flattened value at
   construction, field read, pattern match, call and return boundaries
   (architecture.md's `.flatten()` approach, generalised). Turn
   `rt_107`–`rt_110`, `rt_112` into `pass/` fixtures with `.stdout`
   showing the flattened behaviour (e.g. `P[int | None](first=None)` reads
   back as `None`, not as a nested value). Add the decisions.md test case:
   a function that must tell "nothing there" from "a value that is None"
   returns `Empty | Found(value: T)` and `Found(None)` carries that.
2. **`known/rt_114`**: inference in a generic record field context is
   order-dependent (`W(a=[], b=ins(Tree.Leaf, 1))`). Fix it; move to `pass/`.
3. **Annotation hints win when the arguments fit**: `x: T[int | None] =
   T.R(1, None)` is rejected because `1` and `None` unify `T` to different
   types; with the expected type known, both fit `int | None`. Fixture.

Respect the machine limits. Done when all three are done with fixtures and
the standard "Done means" holds.

## Result

All three items are done.

1. **Optional flattening through generics.** The checker no longer rejects a
   `T | None` field, parameter, result, enum payload, tuple/list element or
   contract hook at an optional `T` (`Type::collapses` now only flags a
   `T | None` inside another generic's type arguments, e.g. `Q[T | None]`,
   which codegen still can't convert). Codegen (`conv` in
   `codegen/rust.rs`) converts between the generic representation
   (`Option<Option<..>>`) and the flat value at: call arguments and results
   (replaces the old `typed.flatten` set), record/enum construction and
   `replace`, field reads, record/variant patterns, contract-hook calls and
   the adapters `i_X` builds for implementations. `rt_107`–`rt_110`, `rt_112`
   are now `pass/` with `.stdout`; `generic_empty_vs_found` is the
   decisions.md `Empty | Found(value: T)` case (`Found(None)` is told apart).
2. **`rt_114`** (`known/` → `pass/`): arguments that can't be typed without
   an expected type (empty list, nullary case of a generic enum such as
   `Tree.Leaf`) now wait until the other arguments have bound the type
   parameters (`Checker::needs_expected`).
3. **Annotation hints win**: when two arguments bind a parameter to types
   that both fit the type the context expects, the expected type is used
   (`generic_annotation_hint` fixture: `T.R(1, None)` as `T[int | None]`).

Judgment calls: `T | None` at `T = None` is converted too (flat `None` is
`()`, generic `Option<()>`) rather than rejected.

## Follow-up (controller review)

- **Canonical representation.** Generic code now keeps `T | None` flat at
  an optional `T`: the runtime trait `ouro_rt::Nullable` (implemented by every
  Ouro type, generated records/enums/contracts included; bound added to every
  generic function parameter) has `canon`, which turns `Some(None)` into
  `None`. It is applied where generic code builds `T | None` from a `T`
  (coercion) and where it indexes a `list[T]`. So a value built inside generic
  code equals, matches and reads the same as one built outside. Fixture:
  `generic_canonical_optional` (`==` is True for record and enum, both ways
  incl. list indexing; field reads print the same).
- **List literal hint.** A list literal now passes the expected element type
  to its elements, so `a=[Tree.Leaf]` works (`rt_114` uses it).

## Notes for controller

- `Q[T | None]` (a generic's type argument that is itself `T | None`) is still
  rejected at an optional `T`.
- Other generic-code builtins that return `T | None` from a `T` (none found
  besides list indexing) would also need `canon`.
