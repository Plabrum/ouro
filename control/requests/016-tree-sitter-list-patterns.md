# 016: bug: tree-sitter grammar rejects list patterns

**Hit by:** `examples/life`. **Tier: bug** (editor/parity).

Repro: put this in any passing fixture or example:

```python
def row_text(cells: list[int]) -> str:
    match cells:
        case []:
            return ""
        case [first, *rest]:
            return ("#" if first == 1 else ".") + row_text(rest)
```

`ouro check` and `ouro run` accept it, but the tree-sitter parity test
(`every_fixture_parses_with_tree_sitter`) reports ERROR nodes at the
`case [` lines (`examples/life/main.ouro` 64:39 to 77:39). `decisions.md`
lists list patterns as decided, so the grammar is behind. I rewrote the
example to use indexing so it passes.

## Controller triage

Bug, accepted. Covered by task 011c (editor layers for match/patterns).
