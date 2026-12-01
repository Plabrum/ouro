# 029: Type errors reported alongside the syntax error that caused them

**Hit by:** editor dogfood. **Tier: bug** (diagnostic quality, sema vs
recovery). Several shapes, one rule: when a line has a syntax error, don't
add semantic errors that only exist because of it.

1. Half-typed name: `if year > l` (cut of `limit`) gives
   `unknown name `l`` and `expected `:` after the `if` condition`
   (`examples/interest` 68, `orders/main` 88, `life` 90, `ledger/main` 160).
   The name being typed is always "unknown".
2. Half-typed case pattern: `case M` (cut of `Mul`) gives
   `` `Op` has no case `M` `` and `expected `:` after the `case` pattern`
   (`calc` 39, `ledger/invoices` 41). The pattern's own syntax error says
   enough.
3. A literal that failed to parse changes inference elsewhere:
   `catalog = build_catalog([` cut gives, besides the unclosed bracket,
   `can't tell what type `S` is in this use of `rule_ids`` two lines later
   (`ledger/main` 107, 114), and a cut `def distinct_slots(e` leaves
   `this empty list needs a type` at `ledger.ouro:271`.
4. Same-line followers: `def main(` cut gives `` `print` is already defined as a
   built-in function `` (`collatz` 37): the next line's `print(` is read as a
   parameter.

## Repro (1, 2)

```python
def f(year: int, limit: int) -> int:
    if year > l
        return 1
    return 0
```
gives `unknown name `l`` then `expected `:` after the `if` condition`.

## Should

A reasonable rule: expressions inside a statement that has a syntax error
are checked for their types but their "unknown name"/"no case" results are
not reported (or the statement is dropped from sema once it has a syntax
error). This is a design choice about error policy, so it is a request, not a
change made here.

## Controller triage

Bug, accepted. Task 025.
