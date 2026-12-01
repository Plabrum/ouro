# 041: cold-start user evidence (tasks 041 and 045)

**Hit by:** the two cold-start user tests (a fresh agent writing small
programs from the docs/guide only), not by an example. **Tier: C — evidence
for Phil, nothing built** (no example needs these; "never add a feature no
example needs").

Recurring wishes, with what the user wrote instead:

- **Tuple unpacking in a comprehension** (`[f(a, b) for (a, b) in pairs]`):
  rejected ("a comprehension's `for` binds one name"). Workaround: a
  helper function that does `match t: case (a, b):` plus a type alias for
  the tuple (045, program 3).
- **Dict/map for counting** (041, word stats): O(n²) recursion over a list
  of records. Same family as JC-014/JC-016 (`Map[K, V]` with function
  values), already Phil's call.
- **Sorting** (041, 045): see JC-016.
- **`any`/`all`, `abs`, early exit from a scan**: `len([x for x in xs if
  p(x)]) > 0` or `sum([...])`; `x if x >= 0 else -x`.
- **`except` inside an expression** (`return xs[i] except: d`): only the
  binding form exists (decided). Message improved in task 047.

## Triage (controller)

C, filed as evidence. The two messages that misled the user (`except`
outside a binding; tuple unpacking in a comprehension) are tier-B wording
fixes, task 047, and the guide gains the idioms.
