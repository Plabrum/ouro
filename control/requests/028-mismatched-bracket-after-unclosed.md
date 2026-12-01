# 028: An unclosed bracket then reports each later closer as "doesn't match"

**Hit by:** editor dogfood: `examples/life/main.ouro` line 26 cut after
`for dr in range(-` (3 diagnostics), line 83 cut after `[1 if (r *` (2),
`examples/ledger/ledger.ouro` line 298 (2), `examples/orders/pricing.ouro`
line 80 (2), `ledger/invoices.ouro` line 49 (2). **Tier: bug** (lexer).

## Reproduction

Take `examples/life/main.ouro`, cut line 83 after `[1 if (r *` (leave the
rest of the file). Output:

```
error: `[` was never closed                         (82:12)
error: `]` doesn't match the `(` it closes           (85:5)
```

After the opening bracket is reported the lexer keeps its remaining stack,
so a later, correctly paired `]` is compared against a `(` that was opened on
the cut line. One missing token, two diagnostics.

## Should

`report_unclosed` already clears the stack for the first bracket it
reports; the "doesn't match" path (`lexer.rs`, the `Some((open, off)) if open
!= want` arm) should, when the mismatching opener is on a line that was
abandoned, drop it silently, or report only the first problem.

## Controller triage

Bug, accepted. Task 025.
