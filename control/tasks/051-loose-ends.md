# 051: Loose ends (messages + guide)

Read `control/IMPLEMENTER.md` and the Notes for controller in
`control/tasks/042-python-habit-diagnostics.md`, plus the Result of
`049-maze-example.md` (guide gap). Small task.

1. A **user-defined** function used as a value (`f = helper`,
   `apply(helper)`) gets the same headline as built-ins since 042:
   "functions can't be used as values yet", with "`helper` is a function;
   call it with `helper(...)`" as the note. Re-snapshot and read the
   affected fixtures.
2. `max(xs, key=f)` / `min(..., key=...)` / any built-in given a keyword
   argument: keep "doesn't take keyword arguments"; for `key=` on
   `max`/`min` add a note: "to pick by a field, compute the field in a
   comprehension, e.g. `max([p.age for p in people])`, or write a short
   recursive function". `fail` fixture.
3. `docs/guide.md`: mention `pass` (where it's allowed, e.g. `case _:
   pass`) with a tested example. Guide test must pass.

Before `IMPLEMENTER DONE`: `git merge mvp`, suite green, `git status`
clean, every file in your Result committed.

Done when the fixtures and guide test pass and the standard "Done means"
holds.

## Result

Changed `compiler/src/sema/check.rs`: a user-defined function used as a value
now has the headline "functions can't be used as values yet" with the note
"`helper` is a function; call it with `helper(...)`" (same shape as built-ins).
A new `builtin_kwarg_error` helper keeps "doesn't take keyword arguments" and,
for `key=` on `max`/`min`, adds the comprehension / recursive-function note
(used by both the one-list and two-value paths). New fixture
`tests/fixtures/fail/user_function_value_and_key.{ouro,stderr}`; re-snapshotted
`min_max_pair_misuse.stderr` and `py_builtin_value.stderr` (only the new note
was added, read by eye). `docs/guide.md`: `pass` paragraph with a tested
example in the `match` section. See it with `cargo test` (fixtures + guide).
Judgment call: the note's example uses `p.age`/`people` verbatim from the task.
