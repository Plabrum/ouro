# 018: adjacent string literals don't concatenate

**Hit by:** `examples/ledger/main.ouro`. **Tier: B.**

Wanted (Python's implicit concatenation, to wrap a long f-string):

```python
print(
    f"  {date}  debit {debit}, "
    f"credit {credit}: {cents}"
)
```

Got: `expected ',' or ')' in the argument list, found a string`.

Wrote instead: built the pieces in named locals (`movement = f"..."`) and
used one f-string per line. Fine, but Python programmers will try this.

## Decided: JC-008

Not added (`docs/judgment-calls.md` JC-008): use `+` inside parentheses. Task 022 adds an error note suggesting `+`.
