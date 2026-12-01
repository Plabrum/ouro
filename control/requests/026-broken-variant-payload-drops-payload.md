# 026: A half-typed enum variant payload makes every use of the variant an error

**Hit by:** editor dogfood, `examples/calc` (`Let(n` at line 18: 7
diagnostics), `examples/orders/model.ouro` (`Shipped(o`: 5),
`examples/ledger/invoices.ouro` (`Approved(`: 2). **Tier: bug** (type error
caused by a syntax error).

## Reproduction

```python
enum E:
    A(n
    B

def g(e: E) -> int:
    match e:
        case A(n):
            return n
        case B:
            return 0
```

```
error: `(` was never closed
error: `E.A` has no payload, so its pattern takes no arguments
```

(Each construction `E.A(1)` adds another "has no payload, so it isn't
called".) While a payload is being typed, the whole file lights up red.

## Should

Only the syntax error. A variant whose payload failed to parse should be
recorded as "payload unknown" (or keep its arity from the tokens that did
parse) and not be checked for payload use, the way a failed initializer keeps
its binding (request 007).

## Controller triage

Bug, accepted. Task 025.
