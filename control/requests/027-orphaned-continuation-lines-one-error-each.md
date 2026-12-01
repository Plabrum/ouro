# 027: A cut-off line followed by its old continuation lines reports one error per line

**Hit by:** editor dogfood. `examples/life` line 90 (6 diagnostics),
`examples/ledger/ledger.ouro` line 138 (6), `examples/orders/pricing.ouro`
line 76 (6), `examples/orders/model.ouro` line 95 `match ` (5).
**Tier: bug** (parser recovery).

## Reproduction

```python
def f() -> int:
    x = w
        1,
        2,
    )
    return 1
```

```
error: unknown name `w`
error: unexpected indentation
error: expected the end of the line, found `,`     (once per orphan line)
error: expected the end of the line, found `,`
error: unmatched `)`
```

This is what the editor shows when you edit the first line of a multi-line
call/list: delete the `(` and every following line gets its own error. Also
`match ` followed by an indented `case` block gives `unknown name `match``
(`match` is a valid name) plus one error per `case` line.

## Should

After "unexpected indentation", skip the whole indented block (and a lone
closing bracket right after it) without further diagnostics, as is done for
an unexpected block elsewhere. For a bare `match` / `match` followed by
`Newline Indent`, say "expected an expression after `match`" rather than
resolving it as a name. The `unknown name` for the half-typed `w` is covered by
request 029.

## Controller triage

Bug, accepted. Task 025.
