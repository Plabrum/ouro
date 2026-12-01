# Build the tree-sitter-ouro parser as a shared library for Neovim.
#
#   make            -> build/ouro.so
#   make generate   -> regenerate src/parser.c from grammar.js (needs the
#                      tree-sitter CLI and node); commit the result
#   make test       -> run the corpus tests (needs the tree-sitter CLI)

CC ?= cc
CFLAGS ?= -O2
OUT ?= build/ouro.so

$(OUT): src/parser.c src/scanner.c src/tree_sitter/parser.h
	@mkdir -p $(dir $(OUT))
	$(CC) $(CFLAGS) -std=c11 -shared -fPIC -I src src/parser.c src/scanner.c -o $(OUT)

generate:
	tree-sitter generate

test:
	tree-sitter test

clean:
	rm -rf build

.PHONY: generate test clean
