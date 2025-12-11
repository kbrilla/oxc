use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::Rule,
};

fn no_implied_eval_diagnostic(span: Span) -> OxcDiagnostic {
    // See <https://oxc.rs/docs/contribute/linter/adding-rules.html#diagnostics> for details
    OxcDiagnostic::warn("Should be an imperative statement about what is wrong")
        .with_help("Should be a command-like statement that tells the user how to fix the issue")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoImpliedEval;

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
    NoImpliedEval,
    eslint,
    nursery, // TODO: change category to `correctness`, `suspicious`, `pedantic`, `perf`, `restriction`, or `style`
             // See <https://oxc.rs/docs/contribute/linter.html#rule-category> for details
    pending, // TODO: describe fix capabilities. Remove if no fix can be done,
             // keep at 'pending' if you think one could be added but don't know how.
             // Options are 'fix', 'fix_dangerous', 'suggestion', and 'conditional_fix_suggestion'
);

impl Rule for NoImpliedEval {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {}
}

#[test]
fn test() {
    use crate::tester::Tester;
    use std::path::PathBuf;

    let pass = vec![
        ("setTimeout();", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        ("setTimeout;", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        ("setTimeout = foo;", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        ("window.setTimeout;", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        (
            "window.setTimeout = foo;",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("window['setTimeout'];", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        (
            "window['setTimeout'] = foo;",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("global.setTimeout;", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("global.setTimeout = foo;", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("global['setTimeout'];", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("global['setTimeout'] = foo;", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("globalThis['setTimeout'] = foo;", None, None, None), // { "ecmaVersion": 2020 },
        ("window.setTimeout('foo')", None, None, None),
        ("window.setInterval('foo')", None, None, None),
        ("window['setTimeout']('foo')", None, None, None),
        ("window['setInterval']('foo')", None, None, None),
        ("window.setTimeout('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("window.setInterval('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("window['setTimeout']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("window['setInterval']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        (
            "global.setTimeout('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "global.setInterval('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "global['setTimeout']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "global['setInterval']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "globalThis.setTimeout('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "globalThis['setInterval']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window[`SetTimeOut`]('foo', 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("global[`SetTimeOut`]('foo', 100);", None, None, Some(PathBuf::from("foo.cjs"))), // {  "ecmaVersion": 6,  "sourceType": "commonjs", },
        (
            "global[`setTimeout${foo}`]('foo', 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("global[`setTimeout${foo}`]('foo', 100);", None, None, Some(PathBuf::from("foo.cjs"))), // {  "ecmaVersion": 6,  "sourceType": "commonjs", },
        ("globalThis[`setTimeout${foo}`]('foo', 100);", None, None, None), // { "ecmaVersion": 2020 },
        (
            "setTimeout(function() { x = 1; }, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setInterval(function() { x = 1; }, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "execScript(function() { x = 1; }, 100);",
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            "window.setTimeout(function() { x = 1; }, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setInterval(function() { x = 1; }, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.execScript(function() { x = 1; }, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout(foo, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setInterval(foo, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.execScript(foo, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "global.setTimeout(function() { x = 1; }, 100);",
            None,
            None,
            Some(PathBuf::from("foo.cjs")),
        ), // {  "sourceType": "commonjs", },
        (
            "global.setInterval(function() { x = 1; }, 100);",
            None,
            None,
            Some(PathBuf::from("foo.cjs")),
        ), // {  "sourceType": "commonjs", },
        (
            "global.execScript(function() { x = 1; }, 100);",
            None,
            None,
            Some(PathBuf::from("foo.cjs")),
        ), // {  "sourceType": "commonjs", },
        ("global.setTimeout(foo, 100);", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("global.setInterval(foo, 100);", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("global.execScript(foo, 100);", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        ("globalThis.setTimeout(foo, 100);", None, None, None), // { "ecmaVersion": 2020 },
        ("foo.setTimeout('hi')", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        ("setTimeout(foo, 10)", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        ("setInterval(1, 10)", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        (
            "execScript(2)",
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            "setTimeout(function() {}, 10)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("foo.setInterval('hi')", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        ("setInterval(foo, 10)", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        (
            "setInterval(function() {}, 10)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("foo.execScript('hi')", Some(serde_json::json!({"env": {"browser": true}})), None, None),
        (
            "execScript(foo)",
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            "execScript(function() {})",
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            "setTimeout(foo + bar, 10)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(foobar, 'buzz')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(foobar, foo + 'bar')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(function() { return 'foobar'; }, 10)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeoutFooBar('Foo Bar')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "foo.window.setTimeout('foo', 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "foo.global.setTimeout('foo', 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            Some(PathBuf::from("foo.cjs")),
        ),
        (
            "var window; window.setTimeout('foo', 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("var global; global.setTimeout('foo', 100);", None, None, Some(PathBuf::from("foo.cjs"))), // {  "sourceType": "commonjs", },
        (
            "function foo(window) { window.setTimeout('foo', 100); }",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "function foo(global) { global.setTimeout('foo', 100); }",
            None,
            None,
            Some(PathBuf::from("foo.cjs")),
        ), // {  "sourceType": "commonjs", },
        (
            "foo('', window.setTimeout);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("foo('', global.setTimeout);", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        (
            r#"
			function execScript(string) {
				console.log("This is not your grandparent's execScript().");
			}

			execScript('wibble');
			"#,
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            r#"
			function setTimeout(string) {
				console.log("This is not your grandparent's setTimeout().");
			}

			setTimeout('wibble');
			"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"
			function setInterval(string) {
				console.log("This is not your grandparent's setInterval().");
			}

			setInterval('wibble');
			"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"
			function outer() {
				function setTimeout(string) {
					console.log("Shadowed setTimeout");
				}
				setTimeout('code');
			}
			"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"
			function outer() {
				function setInterval(string) {
					console.log("Shadowed setInterval");
				}
				setInterval('code');
			}
			"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"
			function outer() {
				function execScript(string) {
					console.log("Shadowed execScript");
				}
				execScript('code');
			}
			"#,
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            r#"
			{
				const setTimeout = function(string) {
					console.log("Block-scoped setTimeout");
				};
				setTimeout('code');
			}
			"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"
			{
				const setInterval = function(string) {
					console.log("Block-scoped setInterval");
				};
				setInterval('code');
			}
			"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("setTimeout('code');", None, None, None), // {  "globals": {}, },
        ("setInterval('code');", None, None, None), // {  "globals": {}, },
        ("execScript('code');", None, None, None), // {  "globals": {}, },
        ("window.setTimeout('code');", None, None, None), // {  "globals": {}, }
    ];

    let fail = vec![
        (
            r#"setTimeout("x = 1;");"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"setTimeout("x = 1;", 100);"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"setInterval("x = 1;");"#,
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            r#"execScript("x = 1;");"#,
            Some(serde_json::json!({"globals": { "execScript": false }})),
            None,
            None,
        ),
        (
            "const s = 'x=1'; setTimeout(s, 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(String('x=1'), 100);",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setInterval('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.execScript('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window['setTimeout']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window['setInterval']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window[`setInterval`]('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window['execScript']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window[`execScript`]('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.window['setInterval']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.window['execScript']('foo')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("global.setTimeout('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.setInterval('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.execScript('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global['setTimeout']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global['setInterval']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global[`setInterval`]('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "ecmaVersion": 6, "sourceType": "commonjs" },
        ("global['execScript']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global[`execScript`]('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "ecmaVersion": 6, "sourceType": "commonjs" },
        ("global.global['setInterval']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.global['execScript']('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("globalThis.setTimeout('foo')", None, None, None), // { "ecmaVersion": 2020 },
        ("globalThis.setInterval('foo')", None, None, None), // { "ecmaVersion": 2020 },
        ("globalThis.execScript('foo')", None, None, None), // { "ecmaVersion": 2020 },
        (
            "setTimeout(`foo${bar}`)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout(`foo${bar}`)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.window.setTimeout(`foo${bar}`)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "global.global.setTimeout(`foo${bar}`)",
            Some(serde_json::json!({"env": {"node": true}})),
            None,
            None,
        ),
        (
            "setTimeout('foo' + bar)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(foo + 'bar')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(`foo` + bar)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "setTimeout(1 + ';' + 1)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout('foo' + bar)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout(foo + 'bar')",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout(`foo` + bar)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.setTimeout(1 + ';' + 1)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        (
            "window.window.setTimeout(1 + ';' + 1)",
            Some(serde_json::json!({"env": {"browser": true}})),
            None,
            None,
        ),
        ("global.setTimeout('foo' + bar)", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.setTimeout(foo + 'bar')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.setTimeout(`foo` + bar)", None, None, Some(PathBuf::from("foo.cjs"))), // { "ecmaVersion": 6, "sourceType": "commonjs" },
        ("global.setTimeout(1 + ';' + 1)", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.global.setTimeout(1 + ';' + 1)", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("globalThis.setTimeout('foo' + bar)", None, None, None), // { "ecmaVersion": 2020 },
        (
            "window?.setTimeout('code', 0)",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "(window?.setTimeout)('code', 0)",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "window?.execScript('code')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "(window?.execScript)('code')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
    ];

    Tester::new(NoImpliedEval::NAME, NoImpliedEval::PLUGIN, pass, fail).test_and_snapshot();
}
