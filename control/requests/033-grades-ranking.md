# 033: ranking records needs a hand-written sort (again)

**Hit by:** `examples/grades` (and before it `examples/report`, request 031,
JC-014). **Tier: B**.

Wanted (rank students by average descending, ties by name):

```python
ranked = sorted(students, key=lambda s: (-s.total, s.name))
```

Wrote instead (`ranks_before`, `insert`, `rank`, ~22 lines of the 214):

```python
def ranks_before(a: Student, b: Student) -> bool: ...   # 5 lines
def insert(student, ranked): ...                        # 9 lines, recursive
def rank(students, ranked): ...                         # 6 lines, recursive
```

A scalar `sorted[T: Ord]` would not help: the keys are a record field plus a
tie-break, which is JC-014's revisit trigger (a), "sort by a record field".

## Triage (JC-016)

Not built. This fires JC-014 trigger (a) (a sort by a record field, second
example after `report`), but the follow-up is function values, which
`decisions.md` reserves for Phil. Options and a recommendation (named
function values with `sorted(xs, key=f)` and `Ord` tuples, no lambdas) are in
`docs/judgment-calls.md` JC-016, awaiting Phil. The examples keep their
hand-written insertion sorts.
