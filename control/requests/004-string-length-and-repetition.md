# 004: `len(s)` and `s * n` for strings

**Hit by:** `examples/primes`, `examples/interest` (task 008).
**Tier: B** (small, unspecified, one obvious answer: Python's).

Lining up columns is the first thing every report-style program does, and
v0 has no way to ask how long a string is or to repeat one.

## What I wanted to write

```python
def pad_left(text: str, width: int) -> str:
    return " " * (width - len(text)) + text

print(pad_left(money(end), 16))
```

## What I had to write

```python
def spaces(count: int) -> str:
    if count <= 0:
        return ""
    return " " + spaces(count - 1)

# The width of a number, computed from the number, because the string's
# length can't be asked for:
def width_of(n: int) -> int: ...

# And for formatted money, a second function that must agree with `money`:
def money_width(cents: int) -> int:
    if cents < 0:
        return 1 + money_width(-cents)
    return 1 + commas_width(cents // 100) + 3

# And for literal headings, the caller counts the letters by hand:
text_column("Deposits", 8, 14)
```

`money_width` duplicating `money`'s layout is the worst part: change one and
the table silently misaligns.

## Suggestion

- `len(s: str) -> int`, counting Unicode code points (Python's answer).
- `str * int` and `int * str`, with a negative count giving `""` (Python's
  answer).

Both are cheap in the runtime. (`len` on lists is already decided for v1;
this is the same name on `str`.) Format specs (request 005) would remove most
of the need, but `len` is still wanted on its own.

## Controller triage

- `len(s: str) -> int` counting code points: **B, built** in task 016
  (recorded in decisions.md).
- `str * int`: **not built for now.** It's the same need as request 005
  (format specs): padding. Decide them together; if 005 lands, `s * n` is
  mostly unnecessary. Minimal language wins the tie.

## Decided: JC-003

`str * int` is not added (`docs/judgment-calls.md` JC-003); the type error gets a note pointing at format specs (task 017).
