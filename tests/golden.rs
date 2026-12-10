use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;

fn assert_matches_upstream(dir: &str, name: &str) {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(dir);
    let source = base.join(format!("{name}.pure.ts"));
    let expected = fs::read_to_string(base.join(format!("{name}.stdout"))).unwrap();
    let code = if expected.starts_with('✓') { 0 } else { 1 };
    Command::cargo_bin("tspure")
        .unwrap()
        .arg("check")
        .arg(source)
        .assert()
        .code(code)
        .stdout(expected);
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
        rejects_top_level_expression_statements => "expression-statements",
        accepts_empty_block_and_statement => "empty-block-and-statement",
    }
}
