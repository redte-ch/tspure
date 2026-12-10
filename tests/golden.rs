use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;

fn assert_matches_upstream(dir: &str, name: &str) {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(dir);
    let source = base.join(format!("{name}.pure.ts"));
    let upstream = fs::read_to_string(base.join(format!("{name}.stdout")))
        .unwrap()
        .replace(" \u{2014} ", ": ");
    let expected = upstream_violations(&upstream);
    let output = Command::cargo_bin("tspure")
        .unwrap()
        .arg(source)
        .output()
        .unwrap();
    let code = if expected.is_empty() { 0 } else { 1 };
    assert_eq!(output.status.code(), Some(code));
    assert_eq!(
        violations(&String::from_utf8(output.stdout).unwrap()),
        expected
    );
}

fn upstream_violations(stdout: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for line in stdout.lines() {
        match line
            .strip_prefix("  Line ")
            .and_then(|it| it.split_once(": "))
        {
            Some((number, message)) => found.push((number.parse().unwrap(), message.to_string())),
            None => {
                if let Some((_, message)) = found.last_mut() {
                    message.push_str(line);
                }
            }
        }
    }
    normalised(found)
}

fn violations(stdout: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for line in stdout.lines() {
        let entry = line
            .trim_start()
            .split_once("  ")
            .and_then(|(number, message)| Some((number.parse().ok()?, message)));
        match entry {
            Some((number, message)) => found.push((number, message.to_string())),
            None if line.starts_with(' ') => {
                if let Some((_, message)) = found.last_mut() {
                    message.push_str(line);
                }
            }
            None => {}
        }
    }
    normalised(found)
}

fn normalised(found: Vec<(usize, String)>) -> Vec<(usize, String)> {
    found
        .into_iter()
        .map(|(line, message)| {
            (
                line,
                message.split_whitespace().collect::<Vec<_>>().join(" "),
            )
        })
        .collect()
}

macro_rules! golden {
    ($dir:literal: $($test:ident => $name:literal),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                assert_matches_upstream($dir, $name);
            }
        )*
    };
}

mod fixtures {
    use super::assert_matches_upstream;

    golden! { "fixtures":
        accepts_basic_types => "valid-basic",
        rejects_class => "invalid-has-class",
        rejects_interface => "invalid-has-interface",
        rejects_enum => "invalid-has-enum",
        rejects_namespace => "invalid-has-namespace",
        rejects_declare => "invalid-has-declare",
        rejects_export_default => "invalid-has-export",
        rejects_import_from_non_pure_module => "invalid-has-import",
        rejects_import_from_node_module => "invalid-import-non-pure",
        rejects_default_import => "invalid-default-import",
        accepts_import_from_pure_module => "valid-with-import",
        accepts_named_exports => "valid-with-exports",
        rejects_let_and_var => "invalid-has-let",
        rejects_let_among_values => "invalid-code-in-values",
        rejects_let_in_function => "invalid-let-in-function",
        rejects_loop_in_function => "invalid-loop-in-function",
        rejects_throw_in_function => "invalid-throw-in-function",
        rejects_void_return => "invalid-void-return",
        rejects_any_return => "invalid-any-return",
        rejects_async_arrow => "invalid-async-arrow",
        rejects_this => "invalid-has-this",
        rejects_this_in_function => "invalid-has-function",
        rejects_io_global => "invalid-has-io",
        rejects_type_assertion => "invalid-type-assertion",
        rejects_assignment => "invalid-assignment",
        rejects_assignment_in_nested_callback => "invalid-nested-impure-callback",
        rejects_date => "invalid-date",
        rejects_eval => "invalid-eval",
        rejects_new_expression => "invalid-new-expression",
        rejects_control_flow_with_impure_bodies => "invalid-has-control-flow",
        rejects_object_assign => "invalid-object-assign",
        rejects_mutating_method => "invalid-mutating-method",
        rejects_math_random => "invalid-nondeterministic",
        reports_wrong_type => "invalid-wrong-type",
        reports_missing_field => "invalid-missing-field",
        reports_bad_union_member => "invalid-bad-union",
        reports_wrong_optional_type => "invalid-optional-wrong-type",
        reports_wrong_type_in_nested_array => "invalid-nested-array",
        reports_wrong_type_in_generic => "invalid-generic",
        reports_unknown_json_parse_result => "invalid-json-parse-any",
        accepts_arrow_functions => "valid-arrow-functions",
        accepts_function_declarations => "valid-function-decl",
        accepts_pure_updates => "valid-pure-updates",
        accepts_unions => "valid-unions",
        accepts_optional_fields => "valid-optional",
        accepts_nested_arrays => "valid-nested-arrays",
        accepts_generics => "valid-generics",
        accepts_narrowed_json_parse => "valid-json-parse-narrowed",
    }
}

mod extra {
    use super::assert_matches_upstream;

    golden! { "extra":
        rejects_export_default_function => "export-default-function",
        rejects_export_default_class => "export-default-class",
        rejects_export_equals => "export-equals",
        rejects_exported_declare => "export-declare-const",
        rejects_declared_class_twice => "declare-class",
        rejects_import_equals => "import-equals",
        accepts_namespace_import_from_pure_module => "import-namespace-pure",
        rejects_default_and_impure_import_together => "import-default-and-named-impure",
        reports_using_as_var => "using-declaration",
        rejects_top_level_control_flow => "control-flow-statements",
        sorts_violations_by_line => "sorted-by-line",
        reports_each_message_once_per_line => "deduplicated-per-line",
        rejects_directive_in_function => "directive-in-function",
        rejects_nested_function_declaration => "nested-function-declaration",
        rejects_async_function_declaration => "async-function-declaration",
        reports_function_at_export_keyword => "export-on-own-line",
        reports_method_at_its_name => "method-name-on-own-line",
        reports_getter_at_its_keyword => "getter-keyword-on-own-line",
        checks_switch_cases_in_function => "switch-in-function",
        checks_both_branches_in_function => "if-else-in-function",
        reports_using_in_function_as_var => "using-in-function",
        rejects_every_banned_global => "every-banned-global",
        rejects_globals_in_type_positions => "global-in-type-position",
        rejects_globals_as_method_names => "global-as-property-name",
        rejects_global_in_shorthand_property => "global-shorthand-property",
        ignores_global_in_export_alias => "global-in-export-specifier",
        rejects_global_as_tuple_label => "global-as-tuple-label",
        ignores_global_in_qualified_type_name => "global-qualified-type-name",
        rejects_global_as_statement_label => "global-as-label",
        ignores_global_as_binding_name => "global-as-parameter-and-type-parameter",
        rejects_super => "super-in-method",
        rejects_as_const => "as-const",
        rejects_angle_bracket_assertion => "angle-bracket-assertion",
        accepts_satisfies => "satisfies-is-allowed",
        rejects_compound_assignments => "compound-assignments",
        rejects_update_expressions => "update-expressions",
        rejects_delete => "delete-expression",
        rejects_await_and_yield => "await-and-yield",
        rejects_class_expression => "class-expression",
        rejects_destructuring_assignment => "destructuring-assignment",
        checks_function_in_default_parameter => "function-in-default-parameter",
        rejects_globals_as_class_member_names => "class-member-names",
        rejects_globals_as_declaration_names => "global-as-declaration-names",
        rejects_globals_as_function_and_class_expression_names => "global-as-function-expression-name",
        rejects_globals_as_default_and_namespace_import_names => "global-as-import-names",
        ignores_global_as_function_declaration_name => "global-as-function-declaration-name",
        ignores_global_as_type_alias_name => "global-as-type-alias-and-catch",
        ignores_globals_in_object_binding_keys => "global-in-object-binding-key",
        rejects_only_computed_global_keys => "global-as-string-and-computed-keys",
        ignores_global_as_export_specifier_local => "global-as-export-specifier-local",
        rejects_global_as_label_once_per_line => "global-as-statement-label-and-break",
        reports_method_before_its_computed_key => "global-as-computed-method-key-order",
        rejects_every_mutating_method => "every-mutating-method",
        rejects_every_object_mutator => "every-object-mutator",
        rejects_prototype_members => "prototype-members",
        rejects_members_in_optional_chains => "optional-chain-members",
        rejects_members_through_non_null_and_templates => "non-null-and-template-access",
        rejects_rest_binding_named_after_mutator => "rest-binding-named-push",
        rejects_computed_binding_keys => "computed-binding-keys",
        rejects_mutator_as_assignment_target => "member-assignment-target",
        rejects_members_on_parenthesised_receivers => "member-on-call-receiver",
        ignores_array_binding_names => "array-binding-is-ignored",
        ignores_members_in_types => "member-in-type-is-ignored",
        ignores_object_literal_keys => "object-literal-keys-are-ignored",
        rejects_top_level_expression_statements => "expression-statements",
        accepts_empty_block_and_statement => "empty-block-and-statement",
    }
}

mod regressions {
    use super::assert_matches_upstream;

    golden! { "regressions":
        rejects_let_in_object_method => "invalid-object-method-let",
        rejects_loop_in_object_method => "invalid-object-method-loop",
        rejects_throw_in_object_method => "invalid-object-method-throw",
        rejects_throw_in_getter => "invalid-getter-throw",
        rejects_loop_in_setter => "invalid-setter-loop",
        rejects_async_method => "invalid-async-method",
        rejects_generator_method => "invalid-generator-method",
        rejects_binding_random_default => "invalid-binding-random-default",
        rejects_bracket_constructor => "invalid-bracket-constructor",
        rejects_bracket_mutation => "invalid-bracket-mutation",
        rejects_bracket_randomness => "invalid-bracket-randomness",
        rejects_constructor_dynamic_code => "invalid-constructor-dynamic-code",
        rejects_destructured_constructor => "invalid-destructured-constructor",
        rejects_destructured_mutator => "invalid-destructured-mutator",
        rejects_extracted_mutator => "invalid-extracted-mutator",
        rejects_nested_binding_default => "invalid-nested-binding-default",
        rejects_object_freeze => "invalid-object-freeze",
        rejects_object_preventextensions => "invalid-object-preventextensions",
        rejects_object_seal => "invalid-object-seal",
        rejects_parameter_mutation_default => "invalid-parameter-mutation-default",
        rejects_parameter_random_default => "invalid-parameter-random-default",
        rejects_parenthesized_randomness => "invalid-parenthesized-randomness",
        accepts_aliased_pure_builtin => "valid-aliased-pure-builtin",
        accepts_computed_pure_builtin => "valid-computed-pure-builtin",
        accepts_ordinary_data_properties => "valid-ordinary-data-properties",
        accepts_pure_computed_array_method => "valid-pure-computed-array-method",
        accepts_pure_defaults_and_bindings => "valid-pure-defaults-and-bindings",
        accepts_pure_local_alias_and_callback => "valid-pure-local-alias-and-callback",
        accepts_pure_method_and_getter => "valid-pure-method-and-getter",
        accepts_pure_namespace_destructuring => "valid-pure-namespace-destructuring",
        accepts_pure_user_method_named_test => "valid-pure-user-method-named-test",
        accepts_safe_standard_operations => "valid-safe-standard-operations",
        accepts_string_replace => "valid-string-replace",
        accepts_string_replaceall_with_callback => "valid-string-replaceall-with-callback",
        accepts_string_split => "valid-string-split",
        rejects_aliased_freeze => "invalid-aliased-freeze",
        rejects_aliased_math => "invalid-aliased-math",
        rejects_aliased_object_mutation => "invalid-aliased-object-mutation",
        rejects_any_call => "invalid-any-call",
        rejects_any_tagged_template => "invalid-any-tagged-template",
        rejects_computed_constructor => "invalid-computed-constructor",
        rejects_computed_random_key => "invalid-computed-random-key",
        rejects_computed_regexp_method => "invalid-computed-regexp-method",
        rejects_dataview_mutation => "invalid-dataview-mutation",
        rejects_destructured_random => "invalid-destructured-random",
        rejects_nested_inferred_any_return => "invalid-nested-inferred-any-return",
        rejects_random_passed_as_callback => "invalid-random-passed-as-callback",
        rejects_regexp_alias => "invalid-regexp-alias",
        rejects_regexp_exec => "invalid-regexp-exec",
        rejects_regexp_test => "invalid-regexp-test",
        rejects_string_match => "invalid-string-match",
        rejects_string_search => "invalid-string-search",
    }
}
