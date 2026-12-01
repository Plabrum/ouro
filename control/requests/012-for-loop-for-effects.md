# 012: no way to loop over a list to print it

**Hit by:** `examples/life`. **Tier: A** (docs already say no `for` loops;
this records the cost).

Wanted:

```python
for row in grid:
    print(row_text(row))
```

Wrote instead: build the whole text with a recursive `grid_text` and a single
`print`. That works, but it means "do something for each item" always turns
into building a string or a recursive function. Maybe `for` as a statement
over a list (not a general loop) is worth a look, or at least a `print`-lines
helper. Tier C if `for` is reopened; otherwise request 011 covers the common
case.

## Decided: JC-006

No `for` statement for now (JC-006); use `print(join(lines, "\n"))` or a tail-recursive function.
