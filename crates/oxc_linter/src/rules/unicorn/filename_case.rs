use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::Rule,
};

fn filename_case_diagnostic(span: Span) -> OxcDiagnostic {
    // See <https://oxc.rs/docs/contribute/linter/adding-rules.html#diagnostics> for details
    OxcDiagnostic::warn("Should be an imperative statement about what is wrong")
        .with_help("Should be a command-like statement that tells the user how to fix the issue")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct FilenameCase;

// See <https://github.com/oxc-project/oxc/issues/6050> for documentation details.
declare_oxc_lint!(
    /// ### What it does
    ///
    /// Briefly describe the rule's purpose.
    ///
    /// ### Why is this bad?
    ///
    /// Explain why violating this rule is problematic.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// FIXME: Tests will fail if examples are missing or syntactically incorrect.
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// FIXME: Tests will fail if examples are missing or syntactically incorrect.
    /// ```
    FilenameCase,
    unicorn,
    nursery, // TODO: change category to `correctness`, `suspicious`, `pedantic`, `perf`, `restriction`, or `style`
             // See <https://oxc.rs/docs/contribute/linter.html#rule-category> for details
    pending, // TODO: describe fix capabilities. Remove if no fix can be done,
             // keep at 'pending' if you think one could be added but don't know how.
             // Options are 'fix', 'fix_dangerous', 'suggestion', and 'conditional_fix_suggestion'
);

impl Rule for FilenameCase {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {}
}

#[test]
fn test() {
    use crate::tester::Tester;
    use std::path::PathBuf;

    let pass = vec![];

    let fail = vec![
        (
            "Options:
			- cases:
			camelCase: true
			kebabCase: true
			Code:
			foo();
			foo();
			foo();
			foo();
			foo();
			foo();
			foo();
			foo();
			foo();
			10 | foo();
			11 |",
            None,
            Some(PathBuf::from("src/foo/foo_bar.mJS")),
        ),
        ("/* Filename foo.JS */", None, Some(PathBuf::from("foo.JS"))),
        ("/* Filename foo.Js */", None, Some(PathBuf::from("foo.Js"))),
        ("/* Filename foo.jS */", None, Some(PathBuf::from("foo.jS"))),
        ("/* Filename index.JS */", None, Some(PathBuf::from("index.JS"))),
        ("/* Filename foo..JS */", None, Some(PathBuf::from("foo..JS"))),
    ];

    // DEBUG: fix_cases is:
    Tester::new(FilenameCase::NAME, FilenameCase::PLUGIN, pass, fail).test_and_snapshot();
}
