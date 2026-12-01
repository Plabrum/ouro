-- Editor dogfooding: "type" every example through the language server in
-- headless Neovim and check that the editor stays sensible.
--
-- Per file, in a scratch copy of the example (the repo is never touched):
--   1. Prefix states: the buffer starts empty and grows a few lines at a
--      time (sampled so the run stays fast; every line for short files).
--   2. Cut states: the whole file with one line cut off mid-line, at
--      places inside expressions, f-strings and `match` arms, so the
--      untyped rest of the file is still there.
--   3. At the end: zero diagnostics, hover on names, go-to-definition
--      (across modules too), and format-on-save leaves the text alone.
--
-- A *cascade* is a diagnostic that is not the single honest report for the
-- thing being typed:
--   * prefix state: an error beyond the first one, other than "unknown
--     name" for a name that the full file defines further down (it is not
--     typed yet, so that is the honest report);
--   * cut state: an error beyond the first one, or any "unknown name" for
--     a name the full file defines (it is just further down).
-- Warnings are counted but never cascades. In prefix states, diagnostics
-- for an unfinished construct ("missing the hook", "missing `return`", ...)
-- are honest too.
--
-- Env: OURO_DOGFOOD_OUT=path writes a JSON report; OURO_DOGFOOD_VERBOSE=1
-- prints every state that has a cascade. Exits nonzero if a measurement
-- exceeds its budget in `dogfood_budget.json` (next to this file), or a
-- final check fails.

local here = vim.fs.dirname(vim.fs.normalize(debug.getinfo(1, 'S').source:sub(2)))
local VERBOSE = vim.env.OURO_DOGFOOD_VERBOSE == '1'
local TIMEOUT = 10000

-- Neovim waits 150 ms after an edit before telling the server; the harness
-- types fast, so don't.
vim.lsp.config('ouro', { flags = { debounce_text_changes = 0 } })

local failures = {}
local function check(cond, msg)
  if not cond then
    failures[#failures + 1] = msg
  end
  return cond
end

local function read_file(path)
  local f = assert(io.open(path, 'rb'))
  local text = f:read('*a')
  f:close()
  return text
end

local function finish(report)
  if vim.env.OURO_DOGFOOD_OUT and report then
    vim.fn.writefile({ vim.json.encode(report) }, vim.env.OURO_DOGFOOD_OUT)
  end
  if #failures > 0 then
    io.stderr:write('nvim dogfood check failed:\n')
    for _, f in ipairs(failures) do
      io.stderr:write('  - ' .. f .. '\n')
    end
    os.exit(1)
  end
  io.stdout:write('nvim dogfood check passed\n')
  os.exit(0)
end

local function fatal(msg)
  check(false, msg)
  finish()
end

local published = {}
local default_handler = vim.lsp.handlers['textDocument/publishDiagnostics']
vim.lsp.handlers['textDocument/publishDiagnostics'] = function(err, result, ctx, config)
  local r = default_handler(err, result, ctx, config)
  local b = vim.uri_to_bufnr(result.uri)
  published[b] = (published[b] or 0) + 1
  return r
end

--- Replace the buffer's text and return its diagnostics once the server
--- has answered for this text. A request after the edit is a barrier: the
--- server handles messages in order and publishes before it answers, so
--- when the (error) reply arrives the diagnostics are for this text.
local function set_and_diagnose(buf, lines, what)
  local before = published[buf] or 0
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  vim.lsp.buf_request_sync(buf, 'ouro/barrier', {}, TIMEOUT)
  if (published[buf] or 0) <= before then
    fatal('no diagnostics were published ' .. what)
  end
  return vim.diagnostic.get(buf)
end

-- ---------------------------------------------------------------------------
-- Which names does a file define at the top level?

local function defined_names(lines)
  local names = {}
  for _, l in ipairs(lines) do
    local n = l:match('^def ([%w_]+)') or l:match('^class ([%w_]+)') or l:match('^enum ([%w_]+)')
      or l:match('^type ([%w_]+)') or l:match('^([%w_]+)%s*:%s*[%w_%[%]]+%s*=')
    if n then
      names[n] = true
    end
  end
  return names
end

--- Name inside an "unknown name" style message (backticks), or nil.
local function unknown_name(msg)
  if msg:lower():find('unknown', 1, true) or msg:lower():find('not defined', 1, true) then
    return msg:match('`([^`]+)`')
  end
end

--- Diagnostics that are the honest report for a construct that is not
--- finished yet in a prefix state (the rest has not been typed).
local function unfinished(msg)
  return msg:find('is missing the hook', 1, true)
    or msg:find('missing `return`', 1, true)
    or msg:find('must leave the function', 1, true)
    or msg:find('is never used', 1, true)
    or msg:find('but nothing in it raises', 1, true)
end

local function sorted(diags)
  table.sort(diags, function(a, b)
    return a.lnum < b.lnum or (a.lnum == b.lnum and a.col < b.col)
  end)
  return diags
end

--- Classify one state. Returns (errors, warnings, cascades, notes).
local function classify(diags, kind, later_names)
  local errors, warnings, cascades = 0, 0, 0
  local seen_error = false
  for _, d in ipairs(sorted(diags)) do
    if d.severity == vim.diagnostic.severity.ERROR then
      errors = errors + 1
      local un = unknown_name(d.message)
      local forward = un and later_names[un]
      if kind == 'prefix' and (forward or unfinished(d.message)) then
        -- honest: not typed yet
      elseif kind == 'cut' and forward then
        cascades = cascades + 1
        seen_error = true
      elseif seen_error then
        cascades = cascades + 1
      else
        seen_error = true
      end
    else
      warnings = warnings + 1
    end
  end
  return errors, warnings, cascades
end

-- ---------------------------------------------------------------------------
-- Choosing states

--- Prefix lengths (in lines) to type: every line for short files, else
--- about `max` evenly spaced ones; always includes the full file.
local function prefix_points(n, max)
  local pts = {}
  if n <= max then
    for i = 1, n do
      pts[#pts + 1] = i
    end
  else
    local step = n / max
    local last = 0
    for k = 1, max do
      local i = math.floor(k * step + 0.5)
      if i > last then
        pts[#pts + 1] = i
        last = i
      end
    end
    if last ~= n then
      pts[#pts + 1] = n
    end
  end
  return pts
end

--- Candidate cut columns on a line (0-based byte offsets of the first
--- character *removed*): after an opening bracket or operator, inside an
--- f-string's braces, inside a `case` pattern, after `return `/`=`.
local function cut_columns(line)
  local cols = {}
  local function add(c)
    if c and c > 0 and c < #line then
      cols[#cols + 1] = c
    end
  end
  local stripped = line:match('^%s*(.-)%s*$')
  if stripped == '' or stripped:sub(1, 1) == '#' then
    return cols
  end
  -- f-string: cut right after `{` and in the middle of the expression.
  local f = line:find('f"', 1, true)
  if f then
    local brace = line:find('{', f, true)
    if brace then
      add(brace) -- `f"...{`
      add(brace + 1)
    end
    add(f + 1) -- `f"`
  end
  if stripped:match('^case ') or stripped:match('^match ') then
    local c = line:find('case ', 1, true) or line:find('match ', 1, true)
    add(line:find('%(') or (c + 5))
    add(line:find(':%s*$') and (line:find(':%s*$') - 1))
  end
  local p = line:find('%(')
  if p then
    add(p) -- `f(`
    add(p + 1)
  end
  local op = line:find(' [%+%-%*/<>=] ')
  if op then
    add(op + 1) -- `a +`
    add(op + 3)
  end
  local ret = line:find('return ', 1, true)
  if ret then
    add(ret + 6)
  end
  return cols
end

--- Up to `max` cut states (line index, column) spread over the file.
local function cut_points(lines, max)
  local all = {}
  for i, line in ipairs(lines) do
    local cols = cut_columns(line)
    if #cols > 0 then
      all[#all + 1] = { i, cols[((i - 1) % #cols) + 1] }
    end
  end
  if #all <= max then
    return all
  end
  local out = {}
  for k = 1, max do
    out[#out + 1] = all[math.floor((k - 0.5) * #all / max) + 1]
  end
  return out
end

-- ---------------------------------------------------------------------------
-- LSP helpers

local function request(buf, method, row, col)
  local params = { textDocument = vim.lsp.util.make_text_document_params(buf), position = { line = row, character = col } }
  local res = vim.lsp.buf_request_sync(buf, method, params, TIMEOUT)
  local r = res and next(res) and res[next(res)].result
  return r
end

local function hover_text(buf, row, col)
  local r = request(buf, 'textDocument/hover', row, col)
  if r and r.contents then
    return type(r.contents) == 'table' and (r.contents.value or vim.inspect(r.contents)) or tostring(r.contents)
  end
end

local function definition(buf, row, col)
  local r = request(buf, 'textDocument/definition', row, col)
  if r then
    return r[1] or r
  end
end

-- ---------------------------------------------------------------------------

local function copy_dir(src, dst)
  vim.fn.mkdir(dst, 'p')
  for name, t in vim.fs.dir(src) do
    if t == 'file' and name:match('%.ouro$') then
      vim.fn.writefile(vim.fn.readfile(src .. '/' .. name, 'b'), dst .. '/' .. name, 'b')
    end
  end
end

local budgets = vim.json.decode(read_file(here .. '/dogfood_budget.json'))

-- (project directory, entry files). Single-file examples are projects of one.
local projects = {}
local examples = vim.fn.getcwd() .. '/examples'
for name, t in vim.fs.dir(examples) do
  if t == 'directory' then
    local files = {}
    for fname, ft in vim.fs.dir(examples .. '/' .. name) do
      if ft == 'file' and fname:match('%.ouro$') then
        files[#files + 1] = fname
      end
    end
    table.sort(files)
    projects[#projects + 1] = { name = name, files = files }
  end
end
table.sort(projects, function(a, b)
  return a.name < b.name
end)

local report = { files = {} }
local tmp_root = vim.fn.tempname()

local function wait_attached(buf, what)
  if not vim.wait(TIMEOUT, function()
    return #vim.lsp.get_clients({ bufnr = buf, name = 'ouro' }) > 0
  end, 5) then
    fatal('the ouro language server did not attach to ' .. what)
  end
end

--- The first use of imported `name` after the imports in `lines`:
--- (0-based row, col), skipping the `from ... import` lines.
local function first_use(lines, name)
  local in_import = false
  for i, l in ipairs(lines) do
    if l:match('^from ') then
      in_import = l:find('%(') and not l:find('%)')
    elseif in_import then
      if l:find('%)') then
        in_import = false
      end
    elseif not l:match('^%s*#') then
      local c = l:find('%f[%w_]' .. name .. '%f[^%w_]')
      if c then
        return i - 1, c - 1
      end
    end
  end
end

for _, proj in ipairs(projects) do
  local dir = tmp_root .. '/' .. proj.name
  copy_dir(examples .. '/' .. proj.name, dir)
  for _, fname in ipairs(proj.files) do
    local label = proj.name .. '/' .. fname
    local path = dir .. '/' .. fname
    local full = vim.fn.readfile(path)
    local later = defined_names(full)
    vim.cmd('silent edit ' .. vim.fn.fnameescape(path))
    local buf = vim.api.nvim_get_current_buf()
    wait_attached(buf, label)
    -- The initial publish for the saved file.
    vim.wait(TIMEOUT, function()
      return (published[buf] or 0) > 0
    end, 1)

    local stat = { states = 0, max_diagnostics = 0, cascades = 0, max_cascades = 0, warnings = 0, bad_states = {} }
    local function measure(lines, kind, what)
      local diags = set_and_diagnose(buf, lines, what)
      local errors, warnings, cascades = classify(diags, kind, later)
      stat.states = stat.states + 1
      stat.warnings = stat.warnings + warnings
      stat.cascades = stat.cascades + cascades
      stat.max_diagnostics = math.max(stat.max_diagnostics, errors + warnings)
      stat.max_cascades = math.max(stat.max_cascades, cascades)
      if cascades > 0 then
        local msgs = {}
        for _, d in ipairs(sorted(diags)) do
          msgs[#msgs + 1] = ('%d:%d %s'):format(d.lnum + 1, d.col + 1, d.message)
        end
        stat.bad_states[#stat.bad_states + 1] = { what = what, diagnostics = msgs }
        if VERBOSE then
          io.stdout:write(('[%s] %s\n    %s\n'):format(label, what, table.concat(msgs, '\n    ')))
        end
      end
    end

    -- 1. Prefix states.
    for _, n in ipairs(prefix_points(#full, 30)) do
      measure(vim.list_slice(full, 1, n), 'prefix', 'prefix of ' .. n .. ' lines')
    end
    -- 2. Cut states.
    for _, pt in ipairs(cut_points(full, 14)) do
      local i, col = pt[1], pt[2]
      local lines = vim.deepcopy(full)
      lines[i] = lines[i]:sub(1, col)
      measure(lines, 'cut', ('line %d cut after `%s`'):format(i, lines[i]:match('^%s*(.-)$')))
    end

    -- 3. Final checks on the complete text.
    local diags = set_and_diagnose(buf, full, 'after typing ' .. label)
    check(#diags == 0, label .. ': want no diagnostics at the end, got ' .. vim.inspect(diags))

    -- Hover: the first `def` and the first class, on the declared name.
    local checked_hover = 0
    for i, l in ipairs(full) do
      local kw, nm = l:match('^(def) ([%w_]+)')
      if not kw then
        kw, nm = l:match('^(class) ([%w_]+)')
      end
      if nm and checked_hover < 3 then
        local text = hover_text(buf, i - 1, l:find(nm, 1, true) - 1)
        check(text and text:find(nm, 1, true) ~= nil,
          label .. ': hover on `' .. nm .. '` (line ' .. i .. ') gave ' .. vim.inspect(text))
        if kw == 'def' and text then
          local ret = l:match('%->%s*(.-):%s*$')
          check(not ret or text:find(ret, 1, true) ~= nil,
            label .. ': hover on `' .. nm .. '` should mention return type `' .. tostring(ret) .. '`, got ' .. vim.inspect(text))
        end
        checked_hover = checked_hover + 1
      end
    end
    -- Hover on a typed parameter's use.
    for i, l in ipairs(full) do
      local pname, ptype = l:match('^def [%w_]+%(([%w_]+): ([%w_]+)')
      if pname and ptype == 'int' then
        for j = i + 1, math.min(i + 12, #full) do
          local c = full[j]:find('%f[%w_]' .. pname .. '%f[^%w_]')
          if c and full[j]:match('^%s') then
            local text = hover_text(buf, j - 1, c - 1)
            check(text and text:find(pname .. ': int', 1, true) ~= nil,
              label .. ': hover on parameter `' .. pname .. '` (line ' .. j .. ') gave ' .. vim.inspect(text))
            break
          end
        end
        break
      end
    end

    -- Go-to-definition on a same-file function call.
    local def_checked = 0
    for i, l in ipairs(full) do
      if def_checked >= 3 then
        break
      end
      for callee in l:gmatch('([%w_]+)%(') do
        local decl_row
        for k, dl in ipairs(full) do
          if dl:match('^def ' .. callee .. '%(') then
            decl_row = k - 1
            break
          end
        end
        if decl_row and decl_row ~= i - 1 and not l:match('^def ') and not l:match('^from ') then
          local c = l:find(callee .. '(', 1, true)
          local loc = definition(buf, i - 1, c - 1)
          check(loc and loc.uri and vim.uri_to_fname(loc.uri) == vim.uv.fs_realpath(path) and loc.range.start.line == decl_row,
            label .. ': go-to-definition of `' .. callee .. '` (line ' .. i .. ') gave ' .. vim.inspect(loc) .. ', want line ' .. (decl_row + 1))
          def_checked = def_checked + 1
          break
        end
      end
    end

    -- Go-to-definition across modules, for each imported name.
    local cross = 0
    local imports = {}
    do
      local text = table.concat(full, '\n')
      for mod, names in text:gmatch('from ([%w_]+) import (%b())') do
        imports[#imports + 1] = { mod, names:sub(2, -2) }
      end
      for mod, names in text:gmatch('from ([%w_]+) import ([^(\n]+)\n') do
        imports[#imports + 1] = { mod, names }
      end
    end
    for _, imp in ipairs(imports) do
      local mod_path = dir .. '/' .. imp[1] .. '.ouro'
      if vim.uv.fs_stat(mod_path) then
        local mod_lines = vim.fn.readfile(mod_path)
        local count = 0
        for nm in imp[2]:gmatch('[%w_]+') do
          if count >= 2 then
            break
          end
          local row, col = first_use(full, nm)
          local want
          for k, dl in ipairs(mod_lines) do
            if dl:match('^def ' .. nm .. '%f[^%w_]') or dl:match('^class ' .. nm .. '%f[^%w_]')
              or dl:match('^enum ' .. nm .. '%f[^%w_]') or dl:match('^type ' .. nm .. '%f[^%w_]')
              or dl:match('^' .. nm .. '%s*[:=]') then
              want = k - 1
              break
            end
          end
          if row and want then
            local loc = definition(buf, row, col)
            cross = cross + 1
            count = count + 1
            check(loc and loc.uri and vim.uri_to_fname(loc.uri) == vim.uv.fs_realpath(mod_path) and loc.range.start.line == want,
              label .. ': go-to-definition of imported `' .. nm .. '` (line ' .. (row + 1) .. ') gave '
                .. vim.inspect(loc) .. ', want ' .. imp[1] .. '.ouro line ' .. (want + 1))
            local text = hover_text(buf, row, col)
            check(text and text:find(nm, 1, true) ~= nil,
              label .. ': hover on imported `' .. nm .. '` gave ' .. vim.inspect(text))
          end
        end
      end
    end
    stat.cross_module_definitions = cross

    -- Format on save leaves the (already formatted) file unchanged.
    vim.api.nvim_buf_set_lines(buf, 0, -1, false, full)
    vim.cmd('silent write')
    check(read_file(path) == read_file(examples .. '/' .. label),
      label .. ': format on save changed the file')
    check(table.concat(vim.api.nvim_buf_get_lines(buf, 0, -1, false), '\n') .. '\n' == read_file(path),
      label .. ': buffer differs from the file after saving')

    -- Budgets.
    local b = budgets[label]
    if not b then
      check(false, label .. ': no budget in dogfood_budget.json (measured ' .. vim.json.encode({
        states = stat.states, max_diagnostics = stat.max_diagnostics, cascades = stat.cascades,
      }) .. ')')
    else
      check(stat.cascades <= b.cascades,
        ('%s: %d cascades, budget %d (run with OURO_DOGFOOD_VERBOSE=1 to see them)'):format(label, stat.cascades, b.cascades))
      check(stat.max_diagnostics <= b.max_diagnostics,
        ('%s: up to %d diagnostics in one state, budget %d'):format(label, stat.max_diagnostics, b.max_diagnostics))
    end
    stat.lines = #full
    report.files[label] = stat
    vim.cmd('silent bwipeout!')
  end
end

finish(report)
