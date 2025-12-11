use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    AstNode,
    ast_util::{self},
    config::GlobalValue,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_eval_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("eval can be harmful.").with_label(span)
}

#[derive(Debug, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoEval {
    /// This `allowIndirect` option allows indirect `eval()` calls.
    ///
    /// Indirect calls to `eval`(e.g., `window['eval']`) are less dangerous
    /// than direct calls because they cannot dynamically change the scope.
    /// Indirect `eval()` calls also typically have less impact on performance
    /// compared to direct calls, as they do not invoke JavaScript's scope chain.
    allow_indirect: bool,
}

impl Default for NoEval {
    fn default() -> Self {
        NoEval { allow_indirect: true }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows referencing the `eval` function. This rule is aimed at preventing
    /// potentially dangerous, unnecessary, and slow code by disallowing the use of
    /// the `eval()` function.
    ///
    /// ### Why is this bad?
    ///
    /// JavaScript’s `eval()` function is potentially dangerous and is often misused.
    /// Using `eval()` on untrusted code can open a program up to several different
    /// injection attacks. The use of `eval()` in most contexts can be substituted for
    /// a better, safer alternative approach to solving the problem, such as using
    /// `JSON.parse()` or `Function` constructors in safer ways.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// const obj = { x: "foo" },
    ///   key = "x",
    ///   value = eval("obj." + key);
    ///
    /// (0, eval)("const a = 0");
    ///
    /// const foo = eval;
    /// foo("const a = 0");
    ///
    /// this.eval("const a = 0");
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// const obj = { x: "foo" },
    ///   key = "x",
    ///   value = obj[key];
    ///
    /// class A {
    ///   foo() {
    ///     this.eval("const a = 0");
    ///   }
    ///
    ///   eval() { }
    ///
    ///   static {
    ///     this.eval("const a = 0");
    ///   }
    ///
    ///   static eval() { }
    /// }
    /// ```
    NoEval,
    eslint,
    correctness,
    config = NoEval,
);

impl Rule for NoEval {
    fn from_configuration(value: serde_json::Value) -> Self {
        serde_json::from_value::<DefaultRuleConfig<NoEval>>(value).unwrap_or_default().into_inner()
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Program(_) if !self.allow_indirect => {
                let globals =
                    ["eval", "global", "window", "globalThis"].into_iter().filter(|name| {
                        ctx.get_global_variable_value(name)
                            .is_some_and(|var| var != GlobalValue::Off)
                    });

                for name in globals {
                    let Some(references) = ctx.scoping().root_unresolved_references().get(name)
                    else {
                        continue;
                    };

                    for reference_id in references {
                        let reference = ctx.scoping().get_reference(*reference_id);
                        let node = ctx.nodes().get_node(reference.node_id());

                        if name == "eval" {
                            ctx.diagnostic(no_eval_diagnostic(node.span()));
                        } else {
                            let mut parent = Self::outermost_mem_expr(node, ctx).unwrap();

                            loop {
                                match parent.kind() {
                                    AstKind::StaticMemberExpression(mem_expr) => {
                                        if mem_expr.property.name == name {
                                            parent = Self::outermost_mem_expr(parent, ctx).unwrap();
                                        } else {
                                            break;
                                        }
                                    }
                                    AstKind::ComputedMemberExpression(computed_mem_expr) => {
                                        if computed_mem_expr
                                            .static_property_name()
                                            .is_some_and(|p| p == name)
                                        {
                                            parent = Self::outermost_mem_expr(parent, ctx).unwrap();
                                        } else {
                                            break;
                                        }
                                    }
                                    _ => break,
                                }
                            }

                            match parent.kind() {
                                AstKind::StaticMemberExpression(mem_expr) => {
                                    if mem_expr.property.name == "eval" {
                                        ctx.diagnostic(no_eval_diagnostic(mem_expr.property.span));
                                    }
                                }
                                AstKind::ComputedMemberExpression(comp_mem_expr) => {
                                    if comp_mem_expr
                                        .static_property_name()
                                        .is_some_and(|name| name == "eval")
                                    {
                                        ctx.diagnostic(no_eval_diagnostic(
                                            comp_mem_expr.expression.span(),
                                        ));
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            AstKind::ThisExpression(_) if !self.allow_indirect => {
                let parent = ctx.nodes().parent_node(node.id());
                let property_info = match parent.kind() {
                    AstKind::StaticMemberExpression(mem_expr) => {
                        Some(mem_expr.static_property_info())
                    }
                    AstKind::ComputedMemberExpression(comp_mem_expr) => {
                        comp_mem_expr.static_property_info()
                    }
                    _ => None,
                };

                let Some((span, name)) = property_info else {
                    return;
                };

                if name == "eval" {
                    let scope_id =
                        ctx.scoping().scope_ancestors(parent.scope_id()).find(|scope_id| {
                            let scope_flags = ctx.scoping().scope_flags(*scope_id);
                            scope_flags.is_var() && !scope_flags.is_arrow()
                        });

                    let scope_id = scope_id.unwrap();
                    let scope_flags = ctx.scoping().scope_flags(scope_id);

                    // The `TsModuleBlock` shouldn't be considered
                    if scope_flags.is_ts_module_block() {
                        return;
                    }

                    let is_valid = if scope_flags.is_top() {
                        ctx.semantic().source_type().is_script()
                    } else {
                        let node = ctx.nodes().get_node(ctx.scoping().get_node_id(scope_id));
                        ast_util::is_default_this_binding(ctx, node, true)
                            && (!scope_flags.is_strict_mode() || scope_flags.is_arrow())
                    };

                    if is_valid {
                        ctx.diagnostic(no_eval_diagnostic(span));
                    }
                }
            }
            AstKind::CallExpression(call_expr) => {
                let is_valid = !self.allow_indirect || !call_expr.optional;
                if is_valid && call_expr.callee.is_specific_id("eval") {
                    ctx.diagnostic(no_eval_diagnostic(call_expr.callee.span()));
                }
            }
            _ => {}
        }
    }
}

impl NoEval {
    fn outermost_mem_expr<'a, 'b>(
        node: &'a AstNode<'b>,
        semantic: &'a LintContext<'b>,
    ) -> Option<&'a AstNode<'b>> {
        semantic.nodes().ancestors(node.id()).find(|parent| {
            !matches!(
                parent.kind(),
                AstKind::ParenthesizedExpression(_) | AstKind::ChainExpression(_)
            )
        })
    }
}

#[test]
fn test() {
    use crate::tester::Tester;
    use std::path::PathBuf;

    let pass = vec![
        ("Eval(foo)", None, None, None),
        ("setTimeout('foo')", None, None, None),
        ("setInterval('foo')", None, None, None),
        ("window.setTimeout('foo')", None, None, None),
        ("window.setInterval('foo')", None, None, None),
        ("window.eval('foo')", None, None, None),
        ("window.eval('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        (
            "window.noeval('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "function foo() { var eval = 'foo'; window[eval]('foo') }",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        ("global.eval('foo')", None, None, None),
        ("global.noeval('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        (
            "function foo() { var eval = 'foo'; global[eval]('foo') }",
            Some(serde_json::json!({"globals": { "global": "readonly" }})),
            None,
            Some(PathBuf::from("foo.cjs")),
        ),
        ("globalThis.eval('foo')", None, None, None),
        ("globalThis.eval('foo')", None, None, None), // { "ecmaVersion": 2017 },
        ("globalThis.noneval('foo')", None, None, None), // { "ecmaVersion": 2020 },
        ("function foo() { var eval = 'foo'; globalThis[eval]('foo') }", None, None, None), // { "ecmaVersion": 2020 },
        ("this.noeval('foo');", None, None, None),
        ("function foo() { 'use strict'; this.eval('foo'); }", None, None, None),
        ("'use strict'; this.eval('foo');", None, None, None), // {  "parserOptions": { "ecmaFeatures": { "globalReturn": true } }, },
        ("this.eval('foo');", None, None, Some(PathBuf::from("foo.mjs"))), // { "ecmaVersion": 6, "sourceType": "module" },
        ("function foo() { this.eval('foo'); }", None, None, Some(PathBuf::from("foo.mjs"))), // { "ecmaVersion": 6, "sourceType": "module" },
        ("function foo() { this.eval('foo'); }", None, None, None), // {  "parserOptions": { "ecmaFeatures": { "impliedStrict": true } }, },
        ("var obj = {foo: function() { this.eval('foo'); }}", None, None, None),
        ("var obj = {}; obj.foo = function() { this.eval('foo'); }", None, None, None),
        ("() => { this.eval('foo') }", None, None, Some(PathBuf::from("foo.mjs"))), // { "ecmaVersion": 6, "sourceType": "module" },
        ("function f() { 'use strict'; () => { this.eval('foo') } }", None, None, None), // { "ecmaVersion": 6 },
        ("(function f() { 'use strict'; () => { this.eval('foo') } })", None, None, None), // { "ecmaVersion": 6 },
        ("class C extends function () { this.eval('foo'); } {}", None, None, None), // { "ecmaVersion": 6 },
        ("class A { foo() { this.eval(); } }", None, None, None), // { "ecmaVersion": 6 },
        ("class A { static foo() { this.eval(); } }", None, None, None), // { "ecmaVersion": 6 },
        ("class A { field = this.eval(); }", None, None, None),   // { "ecmaVersion": 2022 },
        ("class A { field = () => this.eval(); }", None, None, None), // { "ecmaVersion": 2022 },
        ("class A { static { this.eval(); } }", None, None, None), // { "ecmaVersion": 2022 },
        (
            "array.findLast(function (x) { return this.eval.includes(x); }, { eval: ['foo', 'bar'] });",
            None,
            None,
            None,
        ),
        (
            "callbacks.findLastIndex(function (cb) { return cb(this.eval); }, this);",
            None,
            None,
            None,
        ),
        (
            "['1+1'].flatMap(function (str) { return this.eval(str); }, new Evaluator);",
            None,
            None,
            None,
        ),
        ("(0, eval)('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
        (
            "(0, window.eval)('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "(0, window['eval'])('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "var EVAL = eval; EVAL('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "var EVAL = this.eval; EVAL('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "(function(exe){ exe('foo') })(eval);",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        ("window.eval('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
        (
            "window.window.eval('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "window.window['eval']('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "global.eval('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            Some(PathBuf::from("foo.cjs")),
        ), // { "sourceType": "commonjs" },
        (
            "global.global.eval('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            Some(PathBuf::from("foo.cjs")),
        ), // { "sourceType": "commonjs" },
        ("this.eval('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
        (
            "function foo() { this.eval('foo') }",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "(0, globalThis.eval)('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ), // { "ecmaVersion": 2020 },
        (
            "(0, globalThis['eval'])('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ), // { "ecmaVersion": 2020 },
        (
            "var EVAL = globalThis.eval; EVAL('foo')",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        (
            "function foo() { globalThis.eval('foo') }",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ), // { "ecmaVersion": 2020 },
        (
            "globalThis.globalThis.eval('foo');",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ), // { "ecmaVersion": 2020 },
        ("eval?.('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None), // { "ecmaVersion": 2020 },
        ("window?.eval('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
        ("(window?.eval)('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
    ];

    let fail = vec![
        ("eval(foo)", None, None, None),
        ("eval('foo')", None, None, None),
        ("function foo(eval) { eval('foo') }", None, None, None),
        ("eval(foo)", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
        ("eval('foo')", Some(serde_json::json!([{ "allowIndirect": true }])), None, None),
        (
            "function foo(eval) { eval('foo') }",
            Some(serde_json::json!([{ "allowIndirect": true }])),
            None,
            None,
        ),
        ("(0, eval)('foo')", None, None, None),
        (
            "(0, window.eval)('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "(0, window['eval'])('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        ("var EVAL = eval; EVAL('foo')", None, None, None),
        ("var EVAL = this.eval; EVAL('foo')", None, None, None),
        ("'use strict'; var EVAL = this.eval; EVAL('foo')", None, None, None),
        ("function foo() { ('use strict'); this.eval; }", None, None, None),
        ("() => { this.eval('foo'); }", None, None, None), // { "ecmaVersion": 6 },
        ("() => { 'use strict'; this.eval('foo'); }", None, None, None), // { "ecmaVersion": 6 },
        ("'use strict'; () => { this.eval('foo'); }", None, None, None), // { "ecmaVersion": 6 },
        ("() => { 'use strict'; () => { this.eval('foo'); } }", None, None, None), // { "ecmaVersion": 6 },
        ("(function(exe){ exe('foo') })(eval);", None, None, None),
        (
            "window.eval('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "window.window.eval('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "window.window['eval']('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        ("global.eval('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.global.eval('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "sourceType": "commonjs" },
        ("global.global[`eval`]('foo')", None, None, Some(PathBuf::from("foo.cjs"))), // { "ecmaVersion": 6, "sourceType": "commonjs" },
        ("this.eval('foo')", None, None, None),
        ("'use strict'; this.eval('foo')", None, None, None),
        ("function foo() { this.eval('foo') }", None, None, None),
        ("var EVAL = globalThis.eval; EVAL('foo')", None, None, None), // { "ecmaVersion": 2020 },
        ("globalThis.eval('foo')", None, None, None),                  // { "ecmaVersion": 2020 },
        ("globalThis.globalThis.eval('foo')", None, None, None),       // { "ecmaVersion": 2020 },
        ("globalThis.globalThis['eval']('foo')", None, None, None),    // { "ecmaVersion": 2020 },
        ("(0, globalThis.eval)('foo')", None, None, None),             // { "ecmaVersion": 2020 },
        ("(0, globalThis['eval'])('foo')", None, None, None),          // { "ecmaVersion": 2020 },
        (
            "window?.eval('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "(window?.eval)('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        (
            "(window?.window).eval('foo')",
            Some(serde_json::json!({"globals": { "window": "readonly" }})),
            None,
            None,
        ),
        ("class C { [this.eval('foo')] }", None, None, None), // { "ecmaVersion": 2022 },
        ("'use strict'; class C { [this.eval('foo')] }", None, None, None), // { "ecmaVersion": 2022 },
        ("class A { static {} [this.eval()]; }", None, None, None), // { "ecmaVersion": 2022 },
        ("function foo() { 'use strict'; this.eval(); }", None, None, None), // { "ecmaVersion": 3 },
        ("array.findLast(x => this.eval.includes(x), { eval: 'abc' });", None, None, None), // { "ecmaVersion": 2023 },
        ("callbacks.findLastIndex(function (cb) { return cb(eval); }, this);", None, None, None),
        ("['1+1'].flatMap(function (str) { return this.eval(str); });", None, None, None),
        ("['1'].reduce(function (a, b) { return this.eval(a) ? a : b; }, '0');", None, None, None),
    ];

    Tester::new(NoEval::NAME, NoEval::PLUGIN, pass, fail).test_and_snapshot();
}
