# 029: Dropping long linked structures must not overflow the stack (R14)

From the v1 red team: a program that builds a 30-million-node linked list
(a recursive enum such as `List.Cons(head, tail)`) and lets it go out of
scope dies with "stack overflow" although the program itself has no deep
recursion: the generated values are freed recursively. That's a runtime
failure the program didn't ask for.

## Do

Make freeing iterative for recursive enums and records in generated code
(e.g. a generated `Drop` that, when this is the last reference, takes the
recursive child out and loops; `Rc::try_unwrap`/`Rc::get_mut` patterns),
so dropping any chain of any length uses constant stack. Cover recursion
through direct payloads, `T | None` fields, and lists of the type. Keep it
cheap for non-recursive types (don't generate it for them).

Fixture: a `pass/` program that builds a 10-million-node chain, drops it,
and prints something after (must finish quickly, under the memory cap in
`IMPLEMENTER.md`). Show in your Result that it overflowed before the fix.

Done when the fixture passes and the standard "Done means" holds.

## Result

**What changed**
- `runtime/src/lib.rs`: new `ouro_rt::Link<D>`, a `ManuallyDrop<Rc<D>>` that derefs to `D`. `Link::release` frees a chain with a worklist (`Rc::try_unwrap`, push children, loop), so freeing uses constant stack. It allocates nothing for a leaf.
- `compiler/src/codegen/rust.rs`: a type that holds itself directly (payload/field, `T | None`, `list[T]` element, tuple item, through newtypes; generic types too when the type arguments are its own parameters) gets `Link<d_X>` in its wrapper instead of `Rc<d_X>`, plus a generated `impl Drop` that calls `release` with a per-variant/field walk. Other types are untouched (plain `Rc`, no `Drop`).
- Fixture `tests/fixtures/pass/iterative_drop.ouro` (+ `.stdout`): 10M-node chains as a direct-payload enum, `Node | None` record, `list[Tree]` record, and generic `Stack[T]`. Peak RSS ~780 MB, ~5 s in a debug build.

**Before the fix**: the same program printed `runtime error: stack overflow (recursion too deep)` while dropping the `list[Tree]` chain (the direct-payload and `T | None` chains survived 10M on the 256 MB main stack, only because their frames are small; longer chains overflow).

**After**: all four print and finish. `cargo test`, clippy `-D warnings` and `fmt --check` are clean.

**Judgment calls / limits**
- Only *self* recursion is iterative. Mutual recursion (A holds B holds A) still frees recursively.
- Deep `==` (`PartialEq`) on a long chain is still recursive; out of scope.

## Notes for controller
- Mutual recursion between types is not covered by this task's drop (see above); a follow-up would need an SCC-wide worklist.
- Derived `PartialEq` on very long `implements Eq` chains can still overflow the stack.
