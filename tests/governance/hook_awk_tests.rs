//! The tests of the readers of the check of the awk programs of the hooks (issue #203).

use super::print::bare_comparisons;
use super::programs::{Program, awk_programs};
use super::{awk_lines, findings};

/// The operators of the findings in the awk program `code`.
fn ops(code: &str) -> Vec<String> {
    bare_comparisons(code)
        .into_iter()
        .map(|(_, op)| op)
        .collect()
}

#[test]
fn a_comparison_in_print_without_parentheses_is_found() {
    let cases = [
        (r#"END { print same != "" ? same : first }"#, "!="),
        ("{ print 1 < 2 }", "<"),
        ("{ print 1 < 2 ? 3 : 4 }", "<"),
        (r#"{ printf "%d", a >= b }"#, ">="),
        ("{ print a <= b }", "<="),
        ("{ print a, b == c; next }", "=="),
        ("{ print a || b == c }", "=="),
        (r#"{ print a == b > "out" }"#, "=="),
    ];
    for (code, op) in cases {
        assert_eq!(ops(code), [op], "{code}");
    }
}

#[test]
fn a_print_that_goes_on_to_the_next_line_is_read_whole() {
    assert_eq!(
        bare_comparisons("{\n\tprint a,\n\t\tb == c\n}"),
        [(2, "==".to_string())]
    );
    assert_eq!(ops("{ print a &&\n b == c }"), ["=="]);
    assert_eq!(ops("{ print a ||\n b != c }"), ["!="]);
    assert_eq!(ops("{ print a \\\n == b }"), ["=="]);
}

#[test]
fn a_comparison_in_parentheses_a_string_a_regex_or_after_the_statement_is_no_finding() {
    let codes = [
        r#"END { print (same != "" ? same : first) }"#,
        r#"if (verdict == "removed" && (key in head)) print "removed: " key"#,
        r#"{ print "no reference of " (verdict == "new" ? "the head" : "main") " for " key }"#,
        r#"{ print "a == b" }"#,
        r#"{ print "use print x == y" }"#,
        r#"{ print x | "sort" } $1 == 2 { next }"#,
        r#"{ print x > "file"; y = a < b }"#,
        r#"{ print x >> "file" } $1 != 2"#,
        "{ next } # print a == b",
        "{ print a } # a == b",
        "{ print a\n b == c }",
        "{ print a\n} $1 < 3 { next }",
        r#"{ x = sprintf("%d", a == b) }"#,
        "{ print a / b; c = d < e }",
        "$0 ~ /print a == b/ { next }",
        "{ print $1 ~ /<[^/]>/ }",
        "{ print a[i == 1] }",
    ];
    for code in codes {
        assert_eq!(ops(code), Vec::<String>::new(), "{code}");
    }
}

#[test]
fn the_programs_are_the_operands_of_awk_and_the_variables_that_they_name() {
    let script = "printf '%s\\n' \"$a\" | awk -F '\\t' -v n=\"$1\" '$1 == n { print $2 }'\n\
        F='\nfunction f() { return 1 }'\n\
        G=\"$F\"'\nfunction g() { return 2 }'\n\
        x=$(echo \"it's\" | f=\"$b\" awk \"$G\"'{ print }' file)\n\
        H='not awk'\n";
    let codes: Vec<String> = awk_programs(script).into_iter().map(|p| p.code).collect();
    assert_eq!(
        codes,
        [
            "$1 == n { print $2 }",
            "\nfunction f() { return 1 }",
            "\nfunction g() { return 2 }",
            "{ print }",
        ]
    );
}

#[test]
fn awk_after_a_negation_or_a_keyword_is_a_command_awk() {
    let script = "if [ \"$v\" -gt 0 ] && ! awk -v k=\"$k\" '$1 == k' f; then :; fi\n\
        while awk 'NR == 1' g; do :; done\n";
    let codes: Vec<String> = awk_programs(script).into_iter().map(|p| p.code).collect();
    assert_eq!(codes, ["$1 == k", "NR == 1"]);
}

#[test]
fn shell_text_comments_and_here_documents_hold_no_program() {
    let script = "# awk '{ print a == b }'\n\
        echo \"print a == b\" && [ \"$(printf '%s' \"$a\")\" != \"$b\" ]\n\
        cat <<EOF\nawk '{ print a == b }'\ndon't\nEOF\n\
        awk '{ print }' # awk '{ print a == b }'\n";
    assert_eq!(
        awk_programs(script),
        [Program {
            line: 7,
            code: "{ print }".to_string()
        }]
    );
}

#[test]
fn a_finding_names_the_file_the_line_and_the_source() {
    let script =
        "x=1 && [ \"$a\" != \"$b\" ]\nprintf '%s' 'print a == b' | awk '\n\t{ print a == b }\n'\n";
    assert_eq!(
        findings("hook.sh", script),
        ["hook.sh:3: `==` in `{ print a == b }`"]
    );
}

#[test]
fn a_print_goes_on_over_blank_lines_after_a_comma_or_an_operator() {
    assert_eq!(
        bare_comparisons("{ print a,\n\n\tb == c }"),
        [(2, "==".to_string())]
    );
    assert_eq!(ops("{ print a &&\n\n b == c }"), ["=="]);
    assert_eq!(ops("{ print a\n\n b == c }"), Vec::<String>::new());
}

#[test]
fn a_regex_right_after_print_is_no_division() {
    assert_eq!(ops("{ print /a==b/ ? 1 : 0 }"), Vec::<String>::new());
    assert_eq!(ops("{ printf /a<b/ }"), Vec::<String>::new());
    assert_eq!(ops("{ print a / b == c / d }"), ["=="]);
}

#[test]
fn a_program_joined_by_an_escaped_quote_is_one_program() {
    let script = "awk '{ print \"it'\\''s\", a == b }' f\n";
    let codes: Vec<String> = awk_programs(script).into_iter().map(|p| p.code).collect();
    assert_eq!(codes, ["{ print \"it's\", a == b }"]);
    assert_eq!(findings("hook.sh", script).len(), 1);
}

#[test]
fn awk_from_a_variable_is_read_and_guarded() {
    let script = "$AWK -F x '{ print a == b }' f\n\"${MY_AWK}\" '{ print }' g\nAWK=awk\n";
    let codes: Vec<String> = awk_programs(script).into_iter().map(|p| p.code).collect();
    assert_eq!(codes, ["{ print a == b }", "{ print }"]);
    assert_eq!(awk_lines(script), [1, 2]);
    assert_eq!(
        awk_lines("awk '{ }'\n# awk '{ }'\nx | awk -F y\ngawk '{ }'\n"),
        [1, 3]
    );
}
