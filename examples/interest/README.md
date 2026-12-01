# interest

A savings account kept in integer cents: $10,000.00 at 4.50% a year
(450 basis points) compounded monthly, plus a $500.00 deposit each month.

1. A ten-year table of deposits, interest and the year-end balance, with
   money printed as `$12,345.67`.
2. `months_until(balance, rate_bps, deposit, target) -> int | None`: how
   many months until the balance reaches a target, or `None` if it isn't
   reached within 100 years.
3. Balances too large for `int`: every step uses `checked_mul` and
   `checked_add`, so an overflow comes back as `None` and is printed as
   "too large to compute" instead of stopping the program.

Each month's interest is `balance * rate_bps / 120000`, rounded half up to
the cent, then the deposit is added.

## Run it

```
ouro run examples/interest/main.ouro
```

## What it uses

- `int | None` returns, `is None` checks with narrowing after an early
  return, and printing optionals.
- `checked_mul` / `checked_add`, which return `int | None` instead of
  trapping.
- Self tail calls as loops (`balance_after`, `months_from`, `print_years`).
- Conditional expressions, f-strings with format specs (`>14` to
  right-align, `,` for thousands, `02` to zero-pad), floor `//` and `%` for
  splitting cents into dollars and cents.

## What was awkward

- **Money formatting and column alignment** (requests 004 and 005) used
  to be about 60 lines of hand-written helpers (`with_commas`,
  `three_digits`, `money_width`, `money_column`, ...), and `money_width` had
  to be kept in sync with `money` by hand. With format specs (JC-002),
  `money` is `"$" + f"{cents // 100:,}.{cents % 100:02}"` and each table row
  is one f-string (`f"{year:>4}{money(d):>14}..."`), as in Python. What's
  left: no precision on floats, so money stays in integer cents (which it
  should anyway).
- **Checked arithmetic was verbose** (request 006, fixed). `next_balance`
  had four lines of arithmetic and six lines of `if x is None: return None`;
  with `except` on `T | None` (`x = checked_mul(a, b) except: return None`)
  it is four lines.
- **`None` means two things in `months_until`** (request 009). "Not reached
  in 100 years" and "the arithmetic overflowed" both come back as `None`;
  telling them apart needs a three-case enum (v1). So the overflow
  demonstration uses `next_balance` directly, where `None` only means
  overflow.
- **Parameters threaded everywhere** (request 009). `rate_bps` and
  `deposit` are passed, unchanged, through six functions. A record (v1)
  would bundle them.
- **Nested quotes in f-strings** (requests 002 and 007).
  `f"{plural(n, "month")}"` is rejected; single quotes inside work. The
  first attempt also produced a misleading second error.
