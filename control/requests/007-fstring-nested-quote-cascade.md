# 007: Nested same-kind quotes in an f-string also make the binding unknown

**Hit by:** `examples/interest` (task 008), while writing `describe_months`.
**Tier: bug** (diagnostics). Related to request 002's item on `f"{"a"}"`'s
message, which covers the first error but not the cascade.

## Reproduction

```python
def main() -> None:
    x = f"{"a"}"
    print(x)
```

```
error: this `{` in an f-string is never closed with `}`
  --> repro.ouro:2:11
   |
 2 |     x = f"{"a"}"
   |           ^

error: unknown name `x`
  --> repro.ouro:3:11
   |
 3 |     print(x)
   |           ^
```

The second error is a cascade: the binding `x` is dropped because its
initializer failed to lex. Other broken initializers (`x = 1 +`,
`x = "abc`, `x = f"{1"`) report only the one error, so they must keep the
binding. This case should too.

## What I wrote instead

Single quotes inside the braces (`f"{plural(n, 'month')}"`), then switched to
plain locals for readability.

## Controller triage

**Bug, accepted.** Fixed in task 016.
