# 032: a multi-line string literal for embedded data

**Hit by:** `examples/report`. **Tier: C**.

Ouro has no file I/O, so a text-processing program holds its input in a
string constant. Adjacent literals don't join, so the data is a
parenthesised chain of `"...\n"` literals joined with `+`, one per line, with
the `\n` written by hand and a different ending on the last line:

```python
DATA = (
    "north,widget,10,250\n"
    + "south,gadget,3,1999\n"
    + "west,widget,20,240"
)
```

Wanted: a triple-quoted `"""..."""` literal (as in Python) so the data can
be pasted as it would appear in a file.

## Decided: JC-015

Not added (JC-015); use `join([...], "\n")` for multi-line text. Task 030 updates `report`.
