# 043: `docs/guide.md` — a user guide, tested

Read `control/IMPLEMENTER.md` and the Result of
`control/tasks/041-cold-start-user.md` (its docs-gap list and top
frictions are the brief). The design docs (`design.md`, `decisions.md`,
`v0.md`, `v1.md`) are a design log; nobody can learn the language from
them. Write the guide a Python programmer would want. Don't edit those
four docs; the guide must agree with them (where it can't, stop and note
it for the controller).

## Contents

1. **Quick start**: install/build (`cargo build --release`, where the
   binary lands), `ouro run file.ouro`, `check`, `fmt`, the editor setup
   (point at `editors/nvim`), what a program needs (`main`).
2. **Ouro for Python programmers**: a tour by example — values and types,
   `int | None` and `except`, f-strings and format specs, functions and
   tail recursion instead of loops, comprehensions, records/`replace`,
   enums/`match`, `Result`, generics, newtypes, modules/imports/`private`,
   `Date`, contracts and catalogs (short). Each section: a small runnable
   program and its output.
3. **What's different from Python** (one table): no methods on built-ins
   (free functions), no dict/set, no `for`, no mutation, no exceptions,
   functions aren't values yet, `/` vs `//`, overflow traps, list indexing
   returns `T | None` — each with "do this instead".
4. **Built-in reference**: every built-in function with signature, one
   line, and edge cases (`len`, `range`, `sum`, `max`/`min`, `chars`,
   `split`, `join`, `strip`, `parse_int`, `checked_*`, `float`/`int`/`str`,
   `print`, `Date.of`, …): take the list from the compiler's `Builtin::ALL`,
   not from memory. Format specs (the full supported grammar).
5. **Runtime failures**: the allowed ones and what their messages look like.

## Tests (in `compiler/tests/guide.rs`)

- Every ` ```ouro ` block in `docs/guide.md` passes `ouro check`; a block
  followed by an ` ```output ` block is run and its stdout must match. Keep
  the test fast (one build per block is fine but share the target dir;
  if it's slow, combine blocks or mark only some as runnable — say which
  in the Result).
- Every name in `Builtin::ALL` appears in the reference section (so adding
  a built-in without documenting it fails the test).

Before `IMPLEMENTER DONE`: `git merge mvp`, suite green, `git status`
clean, every file in your Result committed.

Done when the guide exists, both tests pass, and the standard "Done means"
holds.

## Result

Wrote `docs/guide.md` (quick start, a tour for Python programmers, the
differences table, the built-in reference with the format-spec grammar,
runtime failures) and `compiler/tests/guide.rs`.

**See it working:** `cargo test -p ouro --test guide` (about 3 s).

- `every_ouro_block_checks_and_outputs_match`: every ` ```ouro ` block is
  written to a file and passes `ouro check`; a block followed by an
  ` ```output ` block is run with `ouro run` and its stdout must match
  exactly. All 20-odd blocks are small, so every output-bearing block is
  run (none were left check-only for speed). They share
  `OURO_TARGET_DIR` / `~/repos/ouro-target`.
- `every_builtin_is_in_the_reference`: each name in `Builtin::ALL` needs a
  `### \`name...\`` heading inside the "4. Built-in reference" section.

**Judgment calls**

- Multi-file illustrations (modules/`private`) and shell lines use
  ` ```text ` fences, so they are not run. The guide says so.
- I documented only what is built. JC-021 (`d.weekday`) and JC-022
  (two-argument `min`/`max`) are decided but belong to task 044; the guide
  currently says `max`/`min` take one list and `Date` has `.year/.month/.day`.
- Verified by hand (not only by blocks): the runtime-failure messages
  (overflow, `//` and `%` by zero, negative `**`, `nan` to `int`, stack
  overflow), `.Nf`, `{n:05}` with a negative number, `Date.of` edge cases, and
  the private-field and newtype errors.
- Ran `git merge mvp` (brought in task 042, so `ouro <cmd> --help` is
  per-command and the guide's claim holds).

## Notes for controller

- After task 044 lands, update `docs/guide.md`: the `max`/`min` reference
  entries ("takes one list, not several arguments") and the `Date` entry
  (`.weekday`). `Builtin::ALL` won't change for these, so the test won't
  remind anyone.
- JC-003 in `judgment-calls.md` says `str * int` is rejected, but JC-018
  (later) built it; the guide follows JC-018 (`"-" * 8` works).
- Triple-quoted strings are not supported (JC-015 was closed as "nothing
  added"), and the guide's table says so.
