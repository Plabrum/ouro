# 011: joining strings (`"".join(parts)`)

**Hit by:** `examples/life`. **Tier: B**.

Wanted, to print a grid:

```python
print("\n".join(["".join(["#" if x == 1 else "." for x in row]) for row in grid]))
```

Wrote instead: two recursive `match cells: case [first, *rest]` functions
(`row_text`, `grid_text`) that concatenate a character at a time. Any program
that renders a list of things needs this. The recursion also nests one call
per element, which is fine at 20 columns but is a stack-depth question for
long rows.

## Decided: JC-005

Built-in `join(parts: list[str], sep: str) -> str` (JC-005). Task 022.
