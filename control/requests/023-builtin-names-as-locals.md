# 023: a local named `sum` is rejected

**Hit by:** `examples/calc`. **Tier: B**.

Wanted: `sum = checked_add(a, b) except: ...` in an `apply` function.
`ouro check` says "`sum` is already defined as a built-in function ... names
can't be rebound or shadowed in Ouro; choose a new name". Consistent with the
no-shadowing rule and the message is clear, but it bit on a very natural
variable name (also likely: `max`, `min`, `len`, `str`, `list`). Wrote
`total` instead. Question for the designer: should built-ins be shadowable by
locals (they aren't a user's own binding), or is the strictness intended?

## Controller triage

No change. `decisions.md` (Paradigm, Decided) lists built-ins among the visible names that can't be shadowed; the message is clear. Recorded for Phil in the build log.
