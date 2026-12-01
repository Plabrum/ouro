# 020: taking a `str` apart (indexing, slicing, `split`, `chars`)

**Hit by:** `examples/calc`. **Tier: B**.

The task suggests a tokenizer/parser from strings "if Ouro's string support
allows it". It doesn't: a `str` can only be built, compared, measured with
`len`, and printed.

Wanted, to tokenize `"1 + 2 * x"`:

```python
def tokens(text: str) -> list[str]:
    return text.split(" ")

ch = text[i]              # one character, as a str
rest = text[i:]           # a slice
digits = text.isdigit()   # or int("42") -> int | None
```

Each of these is rejected today (`indexing a str isn't supported yet`, `a str
has no method split`, no slice syntax, no `ord`/`list(s)`/`int(s)`).

Wrote instead: the syntax trees are built in code with small helper
functions (`num`, `var`, `bin`), and the example prints `show(expr)` rather
than parsing it back.

Suggested minimum: `text[i]` and `text[i:j]` by code point (consistent with
`len`), `split`, and `int(s) -> int | None`. Without these any program that
reads text (a parser, a CSV line, a command) can't be written.

## Decided: JC-010

Nothing added now (`docs/judgment-calls.md` JC-010). Agreed shape for the first example that parses text: `chars`, `split`, `parse_int`.
