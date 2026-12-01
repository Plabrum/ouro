# 025: A `def` whose `(` is never closed also reports a bad indentation further down

**Hit by:** editor dogfooding (task 024), `editors/nvim/test/dogfood.lua`.
**Tier: bug** (parser recovery / lexer). Seen on every example: ~12 of the
cut states, e.g. `examples/collatz/main.ouro` line 9 cut after `def steps_from(`.

## Reproduction (what you have while editing a signature)

```python
def steps_from(
    if n == 1:
        return 1
    return 2


def main() -> None:
    print(1)
```

```
error: `(` was never closed                                  (1:15)
error: this line's indentation doesn't match any enclosing block   (5:1 area)
```

## Editor showed vs should show

Two errors for one missing `)`. The lexer ends the bracket at the first line
that starts with a statement-only keyword (`return`), which here is already
inside the body (indent 8), so an INDENT is emitted for it and the next
dedent (to 4) matches no level. Expected: just `` `(` was never closed ``.
Likely fix: after `report_unclosed` for the "statement keyword" reason,
re-seed the indent stack from that line's own indentation instead of
treating the swallowed lines as outside the bracket (lexer `newline`/
`start_line`). Not a one-function change (it touches the indentation
bookkeeping), so left for the controller.

## Controller triage

Bug, accepted. Task 025.
