# 027: Diagnostic review

The controller doc requires it: every `fail` fixture must point at the right
Ouro file, line and column, with a message a Python programmer would
understand, and nothing user-facing may mention Rust.

## Do

1. Go through **every** `tests/fixtures/fail/**/*.stderr` (and `warn/`,
   `trap/`). For each: is the primary span on the actual mistake? Is the
   message clear to a Python programmer who has never seen Ouro (no
   compiler jargon like "unify", "DefId", "instantiate", "scrutinee",
   "monomorphize"; say what to do)? Are notes useful, not noise? Keep a
   table: fixture, verdict (ok / reworded / span fixed), one-line reason.
2. Fix what's wrong in the compiler's message text and spans. Regenerate
   snapshots and review each diff by eye.
3. Known: comparing two different records that are both named `Point` (from
   two modules) says "can't compare `Point` with `Point`". When two
   different types print the same, qualify them with their module
   (`geometry.Point` vs `shapes.Point`) everywhere in diagnostics and hover.
   Fixture.
4. Grep all user-facing strings in the compiler and runtime for `Rust`,
   `rustc`, `cargo`, `crate`, `panicked`, `unwrap`, `Option<`, `Rc<` and
   similar; any reachable one is a bug to fix.

Keep context small: work through the fixtures in batches by name prefix.

## Done when

The table is in your Result; every fixture reviewed; the standard "Done
means" holds.

## Result

Every `fail/`, `warn/` and `trap/` snapshot was read against its source.
Most were already good; changes:

- **Span fixed:** `fstring_spec_comma_on_float` — the error named `,` but
  underlined the whole spec (`>10,`); it now underlines only the `,`. Same for
  `fstring_spec_zero_on_float` / `fstring_spec_zero_on_str` (now just the `0`).
- **Same-named types (item 3):** types whose name is shared by a type in another
  module now print as `module.Name` in every diagnostic, including the
  "different records / distinct types" notes (`Type::message_name`,
  `Resolution::qualified_type_names`, installed per `check` run in a
  thread-local read by `Type`'s `Display`, so hover text gets it too).
  Fixture `fail/same_name_types/` (`can't compare geometry.Point with
  shapes.Point`, and a wrong-argument case). Unit test in `sema/types.rs`.
- **Rust leaks (item 4):** grep of all user-facing strings found one reachable
  mention: the failure to start the build tool said "(`cargo`)"; it now says
  "can't start the build tool needed to run programs". The generated-program
  runtime had no panic hook, so any stray panic would have printed
  "thread 'main' panicked at ..."; `run_main` now installs a hook that prints
  `runtime error: the program stopped unexpectedly` (exit 101). The compiler
  already had an ICE hook; the ICE path never shows build output. Remaining
  words "unwrap/unwraps" appear only in Ouro terms (`except` unwraps a
  `Result`; `.value` unwraps a newtype) and are left as is.

### Table (ok = span on the mistake and clear wording; no change)

| fixture(s) | verdict | reason |
|---|---|---|
| adjacent_strings, bad_main_signature, bare_expression_statement, call_missing_arg, call_unknown_keyword | ok | span on the mistake; notes say what to write |
| cascade_bare_match, cascade_cut_return, cascade_enum_payload_unclosed, cascade_half_typed_case, cascade_half_typed_name, cascade_mismatched_bracket, cascade_orphan_continuation, cascade_unclosed_paren_in_def | ok | one error each at the first break; no follow-on noise (cut_return's "unexpected indentation" is terse but points at the right line) |
| comprehension_shadowing, condition_not_bool, contract_value_eq, date_eq_wrong_type, discarded_result, empty_list_no_type | ok | clear, with the fix in the note |
| enum_eq_not_implemented, enum_lowercase_variant, enum_unknown_variant, enum_unqualified_constructor | ok | includes did-you-mean / the case list |
| except_block_falls_through, except_not_fallible, float_eq, fstring_nested_same_quote, generic_cannot_infer, generic_distinct_types, generic_eq_bound, generic_eq_missing_bound | ok | "T" appears only because the user wrote it |
| fstring_spec_alternate, _bool, _center, _conversion, _debug, _empty, _equals_align, _fill, _nested_width, _optional, _precision, _presentation_type, _sign, _underscore, _width_too_large, _zero_with_align, _zero_with_comma, _zero_without_width | ok | span on the spec; note lists what is supported |
| fstring_spec_comma_on_float, _zero_on_float, _zero_on_str | span fixed | now point at the single offending `,` / `0` |
| fstring_spec_comma_on_str | ok | already a one-character span |
| import_cycle, import_unknown_module, import_unknown_name | ok | cycle shows both files; unknown name gets did-you-mean when close |
| in_non_eq_element, in_not_a_list, in_type_mismatch, int_float_mix, int_slash, is_none_on_non_optional | ok | |
| join_shadowed, join_wrong_args, len_wrong_argument, list_builtins_misuse, list_float_eq, list_index_used_as_int, list_mixed_types, long_source_lines | ok | windowed long lines read well |
| list_pattern_not_exhaustive, match_guard_not_exhaustive, match_missing_case, match_unreachable_arm, missing_return | ok | names the unhandled value |
| module_extra_hook, module_missing_constant, posting_id_not_literal, posting_missing_entries, posting_missing_id, posting_without_import, posting_wrong_return_type, posting_wrong_source_type | ok | "hook" is Ouro's own term from the contract docs |
| newtype_mix, newtype_not_base, optional_used_as_int, pattern_wrong_type | ok | |
| private_decl_access, private_field_access, private_field_construct, private_field_replace, rt_101_private_field_pattern, rt_106_import_twice | ok | cross-file labels point at the declaration |
| property_not_narrowed, record_add_required_field, record_eq_non_eq_field, record_eq_not_implemented, record_field_reassign, record_missing_field, record_nominal_mismatch, record_positional_construction, record_unknown_field, record_wrong_field_type, replace_unknown_field, result_discarded | ok | |
| rt_003_nested_too_deeply, rt_004_long_chain_too_deep, rt_006_mixed_chains_too_deep | ok | note says what to do |
| rt_102_value_cycle_method, rt_103_value_cycle_property, rt_104_value_cycle_default_hook | ok | shows the cycle path |
| rt_105_generic_eq_note, rt_113_generic_field_unresolved_param | ok | |
| rt_107, rt_108, rt_109, rt_110, rt_112 (nested optional) | ok | span is the binding/declaration that uses the type, since types carry no span; wordy but understandable |
| run_no_main, shadowed_builtin, shadowed_local, shadowed_param, str_times_int_note, sum_of_str | ok | |
| syntax_augmented_assign, syntax_bad_dedent, syntax_bad_indent, syntax_chained_comparison, syntax_error_then_type_error, syntax_fstring_expr, syntax_int_too_large, syntax_missing_colon, syntax_number_literals, syntax_recovery_two_functions, syntax_reserved_words, syntax_tab_indent, syntax_top_level_statement, syntax_unclosed_paren, syntax_unterminated_string, syntax_while | ok | |
| toplevel_self_reference, tuple_index, two_unrelated_errors, type_mismatch_arg, type_mismatch_return, unknown_name, unreachable_code | ok | |
| same_name_types (new) | new fixture | `geometry.Point` vs `shapes.Point` |
| warn/unused_function, unused_in_branch, unused_local | ok | |
| trap/div_by_zero, mod_by_zero, overflow_add, overflow_mul, overflow_neg, pow_negative, rt_001_stack_overflow, rt_002_out_of_memory | ok | `runtime error: ... at file:line:col` |

## Notes for controller

- Qualified names use a thread-local set per `check` run; an LSP process
  analysing two projects on one thread would show the later project's
  qualification until the next check (harmless in practice).
- `from shapes import Point` plus `geometry.Point` works, but a qualified type
  in an annotation (`c: shapes.Point`) isn't parsed (`expected =, found .`), so
  a user can't *write* the qualified name the messages now print.
- Nested-optional errors (rt_107..112) point at the binding rather than the
  type annotation; fixing needs spans on `Type`.
