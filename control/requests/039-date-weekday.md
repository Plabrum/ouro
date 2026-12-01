# 039: `Date` has no weekday or day arithmetic

**Hit by:** `examples/payroll`. **Tier: B.**

Pro-rating by working days needs the day of the week. Wanted:

```python
days = [d for d in range(first, last + 1) if Date.of(2026, 3, d) ... .weekday() < 5]
```

Wrote instead (`examples/payroll/model.ouro`, `weekday`, 9 lines): the
days-since-1970 civil-calendar algorithm on raw `year/month/day` ints, plus
`is_workday` and `working_days_from` (5 lines). It is easy to get wrong
(month rotation, era arithmetic); I checked it against Python's `datetime`
on the whole expected output. Also missing: days in a month (the period
carries `days: int` by hand) and adding days to a `Date`.


## Judgment (JC-021)

Decided: build `Date.weekday`, an `int` property spelled like `.year`, Monday = 0 to Sunday = 6 (Python numbering), total, no failure. Days-in-month and `Date` plus days are not built until an example needs them. See `docs/judgment-calls.md` JC-021.
