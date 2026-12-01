-- Minimal init for the headless Neovim check. Run from the repo root:
--
--   nvim --headless --clean -u editors/nvim/test/minimal_init.lua \
--     -l editors/nvim/test/check.lua
--
--   OURO_LSP=1 nvim --headless --clean -u editors/nvim/test/minimal_init.lua \
--     -l editors/nvim/test/lsp.lua
--
-- OURO_PARSER may point at a compiled parser; otherwise the default
-- editors/tree-sitter-ouro/build/ouro.so is used.

local here = vim.fs.dirname(vim.fs.normalize(debug.getinfo(1, 'S').source:sub(2)))
local nvim_dir = vim.fs.dirname(here)
vim.opt.runtimepath:prepend(nvim_dir)
vim.opt.swapfile = false
vim.opt.showmode = false
vim.opt.shortmess:append("F")

require('ouro').setup({
  parser_path = vim.env.OURO_PARSER,
  -- OURO_LSP=1 starts `ouro lsp` (found on PATH) for the LSP check.
  lsp = vim.env.OURO_LSP == '1',
})
