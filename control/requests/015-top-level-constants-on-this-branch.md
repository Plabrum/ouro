# 015: top-level constants (evidence for 003)

**Hit by:** `examples/life`. **Tier: A** (request 003, built by task 013).

This branch does not have task 013 yet, so `WIDTH = 20` at the top level is
rejected ("expected a declaration"). I wrote `def width() -> int: return 20`
(also `height`, `generations`). Switch the example to constants once 013 is
merged.

## Controller triage

Resolved: task 013a landed top-level constants. `examples/life` should switch to them.
