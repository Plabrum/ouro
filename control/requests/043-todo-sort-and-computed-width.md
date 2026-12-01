# 043: sorting by a key, and a computed field width (and the 042 lookup again)

**Hit by:** `examples/todo`. **Tier: A** (cosmetic; the program works).

## 1. Sorting tasks by (due date, id)

Wanted (Python): `sorted(tasks, key=lambda t: (t.due, t.id))` (1 line).

Wrote instead (`examples/todo/table.ouro`): `before(a, b)` (4 lines), a
recursive `insert` (9 lines) and a tail-recursive `order` accumulator
(6 lines): 19 lines plus blank lines, 3 functions, for a one-line intent.
This is the third hit after `report` and `grades` (see JC-016, request 033).
Nothing was done about it, as the task said.

## 2. Padding to a width known only at run time

Wanted: `f"{t.title:<{w}}"` where `w` is the longest title in the table.
Computed widths in format specs are a compile error (guide, format specs).

Wrote instead: a 2-line helper `pad(text, width)` =
`text + " " * max(width - len(text), 0)`, used once, inside `row`.

## 3. Weekday name from `Date.weekday`

Wanted: `DAYS[d.weekday]` as a `str`. The index is `str | None`, so it needs a
4-line `day_name` helper with an `except` that returns a dead `"???"`.
This is request 042 (indexing with a default) again; `todo` is its third hit.

## Triage (controller)

Evidence for decisions already waiting on Phil; nothing built.
- Sort by key: **JC-016** (third example: `report`, `grades`, `todo`).
- Computed width in a format spec: outside JC-002's strict subset; first hit,
  2-line `pad` helper. Recorded as evidence.
- Weekday-name lookup: **JC-007** / request 042 (third hit).
