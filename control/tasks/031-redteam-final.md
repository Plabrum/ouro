# 031: Red team, final round

Read `control/tasks/009-redteam-v0.md` and `control/tasks/023-redteam-v1.md`
(Do sections and Result tables) so you don't repeat attacks. Attack what
landed since 023:

- optional flattening through generics and the canonical representation
  (task 026): `==`, `match`, printing, `in`, list indexing, contract hooks,
  nested generic records, `replace`, `except` — any way to observe
  `Some(None)` vs `None`, or to get rustc to reject generated code;
- `chars`, `split`, `parse_int` (and `strip` if task 030 has landed;
  `git merge mvp` first) vs Python on edge inputs (unicode, empty, signs,
  `i64` bounds, whitespace);
- iterative drop (task 029): mutual recursion between types (A holds B holds
  A) still frees recursively — make that iterative too (an SCC-wide
  worklist) with a fixture; and deep `==` on a long `implements Eq` chain
  overflows the stack — make generated equality iterative for self- and
  mutually-recursive types, or, if that's disproportionate, record it under
  Notes for controller with numbers;
- `in`, `join`, parenthesized imports, format specs combined with all of
  the above;
- differential testing vs `python3` again, now with records/enums/lists in
  the generated programs where they're valid Python (dataclasses aren't;
  keep to the shared subset).

Every hole → fixture `rt_2NN_slug` + fix (or `known/` + reason). Respect the
machine limits (`timeout`, memory caps). Before finishing, `git merge mvp`
and get the suite green.

Done when a table of attacks is in your Result and the standard "Done
means" holds.

## Result

One real hole, fixed with a fixture: mutually recursive types still freed
recursively. Everything else held. `git merge mvp` was a no-op (already up to
date); task 030 (`strip`) has not landed on `mvp`, so `strip` was not attacked.
`cargo test`, clippy, `fmt --check` and every example are green.

### What changed

- **Iterative drop for groups of types that hold each other**
  (`codegen/rust.rs`: `drop_group`, `link_walk`, `drop_impl`;
  `ouro_rt::Link::release_group`, `ouro_rt::Work`). Types reachable from each
  other through fields (directly, `T | None`, lists, tuples, newtypes) form a
  group. Each member's `Drop` calls `release_group` with a generated `z_Type`
  function that frees one value if it was the last reference and pushes a
  closure per held group member onto one shared worklist, so a chain
  A → B → A → … is freed in a loop. Self-recursive-only types keep the task
  029 path. A group with a generic member (or a cycle that goes through a
  generic type such as `Box[A]`) still uses the 029 self-only handling for each
  type, so such a cycle still frees recursively (see notes).
- Fixtures: `pass/rt_201_mutual_drop` (two records, an enum and a record, a
  three-way cycle through a list; the last overflows the stack without the
  fix), `pass/rt_202_text_edges`, `pass/rt_203_optional_flattening` (the
  latter two are regression fixtures for attacks that held).

### Attacks

| # | Attack | Outcome | Fixture |
|---|---|---|---|
| 1 | Mutual recursion A ↔ B, 40M nodes dropped | Stack overflow in the destructor. **Fixed.** | `rt_201` |
| 2 | Enum ↔ record cycle; X → list[Y] → Z → X ring (6M nodes) | Ring overflowed before the fix. **Fixed.** | `rt_201` |
| 3 | Cycle through a newtype, tuple in list, `Box[A \| None]` (generic hop), non-recursive `Holder` of a group member, shared sub-values | Build, run, compare and drop correctly. | none |
| 4 | Deep `==` on `implements Eq` chains | Chains whose recursive field is last (`N \| None`, enum payload) don't overflow even at 20M (the compiler turns the last comparison into a loop). A `list[T]` of children overflows between 4M and 8M deep (256 MiB stack). Not fixed, see notes. | none |
| 5 | Optional flattening via generics: `==`, `match` (`Just(None)`, tuple patterns), printing, `in` (`list[T \| None]`, `T: Eq`), list indexing, `replace`, `except` (generic and not), conditional expressions, comprehensions into `list[T \| None]`, nested `Box[Box[int \| None]]`, `Pair[T, U]` at both `None`, `T = None`, contract hooks (`C[int \| None]`, default hook indexing `list[T]`), generic `Eq` records inside lists | `Some(None)` is never observable; values built inside and outside generic code are equal and match alike. No rustc failure. | `rt_203` |
| 6 | `Result[T \| None, E]` return at `T = int \| None` | Rejected with an Ouro message (known limitation of task 026). | none |
| 7 | `chars`/`split`/`parse_int`/`len`/`join`/`in`/format specs vs Python: about 700 cases over 3 seeds (empty, signs, `+`/`-` alone, `i64` and `i64+1` bounds, 20+ digits, leading zeros, whitespace, NBSP, ZWSP, combining marks, emoji, Arabic digits, `_`, NUL, braces, quotes, multi-char and non-ASCII separators, `sep` empty is `chars`) | Identical to Python (with `parse_int`'s documented stricter grammar modelled). | `rt_202` (subset) |
| 8 | Parenthesized imports: multi-line, comments inside, trailing comma, single-name with comma, with dotted `import` of the same module, generic types across modules | Correct. | none |
| 9 | Differential vs `python3` with records, enums, lists, tuples, `match` (list patterns, guards, record and enum patterns), comprehensions with filters, `replace`, f-strings with specs, `in`, `join`, `chars`, `split`, `parse_int`, `max`, indexing: 139 random programs, 16 functions × 4 calls each, generated as a pair (Ouro and Python renderings) | Identical output. | none |
| 10 | Generic mutual recursion (`Forest[T]` ↔ `Tree[T]`) builds and compares | Runs, correct. | none |

### Judgment calls

- Grouping is limited to non-generic types: dropping a generic type's `Rc`
  through a type-erased worklist would need `'static` bounds on the `Drop`
  impl, which Rust doesn't allow beyond the struct's own bounds.
- A cycle that passes through a generic type (`A` → `Box[A | None]` → `A`)
  is not iterative: the generic hop is not in a group.

## Notes for controller

- **Deep `==` on recursive `Eq` types is not iterative** (judged
  disproportionate). A `list`-of-children tree overflows the 256 MiB stack
  comparing roughly 8M-deep structures (4M passes); chains whose recursive
  field is last compare in a loop (20M passed). Making generated equality
  iterative needs a per-type pairwise worklist walk like `link_walk` but
  with shape-mismatch handling; I left it. A structure that deep already needs
  several hundred MB, and it is the accepted stack-exhaustion failure.
- **Mutual recursion through a generic type is still recursive on drop**
  (see judgment calls).
- **Inference** is still order-dependent: `hasb([Box(item=None)], n)` with
  `hasb[T](xs: list[Box[T]], x: T)` says it "can't tell what type `T` is"
  because the list literal is typed before `x` binds `T`. A false rejection,
  not unsound (same family as the known `rt_114` shape).
- `x is None` on a `None`-typed value in generic code says "only a value of
  type `T | None` can be `None`", which mentions `T` when the user wrote none.
- `strip` (task 030) was not on `mvp`, so it was not attacked.
