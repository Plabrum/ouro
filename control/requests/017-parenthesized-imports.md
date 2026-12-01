# 017: parenthesized multi-line imports

**Hit by:** `examples/ledger/main.ouro`. **Tier: B.**

Wanted (as in Python):

```python
from ledger import (
    Account,
    Ledger,
    PostingCatalog,
    build_catalog,
)
```

Got: `expected a name to import, found '('`.

Wrote instead: one 170-character `from ledger import ...` line. An app that
uses a platform module widely hits this immediately. One obvious answer:
accept `( ... )` with an optional trailing comma, like call arguments.

## Controller triage

B, accepted. Built by task 022 (recorded in decisions.md).
