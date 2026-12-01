# 021: turning `T | None` into a `Result` at the call site

**Hit by:** `examples/calc`. **Tier: B**.

`checked_add`, `checked_sub`, `checked_mul` and `checked_div` return
`int | None`; `eval` wants `Result[int, EvalError]`. Wanted:

```python
def apply(op: Op, a: int, b: int) -> Result[int, EvalError]:
    match op:
        case Add:
            return checked_add(a, b) or_else Err(EvalError.Overflow)   # or .ok_or(...)
```

Wrote instead, four times over:

```python
total = checked_add(a, b) except:
    return Err(EvalError.Overflow)
return Ok(total)
```

Three lines and a throwaway name per operator, all saying "None means
overflow". Something like `ok_or(opt, err) -> Result[T, E]` (a built-in
function, like `checked_*`) would make each case one line and is the usual
bridge between the two error styles in `decisions.md`.

## Decided: JC-011

Nothing added (JC-011): `x = checked_add(a, b) except: return Err(...)`. `ok_or(opt, err)` agreed if two examples need it.
