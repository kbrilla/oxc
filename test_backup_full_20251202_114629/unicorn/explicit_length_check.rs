use oxc_ast::{
    AstKind,
    ast::{BinaryExpression, Expression, LogicalExpression, StaticMemberExpression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator, LogicalOperator};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    AstNode,
    context::LintContext,
    rule::Rule,
    utils::{get_boolean_ancestor, is_boolean_call, is_boolean_node},
};

fn non_zero(span: Span, prop_name: &str, op_and_rhs: &str, help: Option<String>) -> OxcDiagnostic {
    let mut d = OxcDiagnostic::warn(format!(
        "Use `.{prop_name} {op_and_rhs}` when checking {prop_name} is not zero."
    ))
    .with_label(span);
    if let Some(x) = help {
        d = d.with_help(x);
    }
    d
}

fn zero(span: Span, prop_name: &str, op_and_rhs: &str, help: Option<String>) -> OxcDiagnostic {
    let mut d = OxcDiagnostic::warn(format!(
        "Use `.{prop_name} {op_and_rhs}` when checking {prop_name} is zero."
    ));
    if let Some(x) = help {
        d = d.with_help(x);
    }
    d.with_label(span)
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum NonZero {
    #[default]
    GreaterThan,
    NotEqual,
}

impl NonZero {
    pub fn from(raw: &str) -> Self {
        match raw {
            "not-equal" => Self::NotEqual,
            _ => Self::GreaterThan,
        }
    }
}
#[derive(Debug, Default, Clone, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct ExplicitLengthCheck {
    /// Configuration option to specify how non-zero length checks should be enforced.
    ///
    /// `greater-than`: Enforces non-zero to be checked with `foo.length > 0`
    /// `not-equal`: Enforces non-zero to be checked with `foo.length !== 0`
    non_zero: NonZero,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce explicitly comparing the length or size property of a value.
    ///
    /// ### Why is this bad?
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const isEmpty = foo.length == 0;
    /// const isEmpty = foo.length < 1;
    /// const isEmpty = 0 === foo.length;
    /// const isEmpty = 0 == foo.length;
    /// const isEmpty = 1 > foo.length;
    ///
    /// const isEmpty = !foo.length;
    /// const isEmpty = !(foo.length > 0);
    /// const isEmptySet = !foo.size;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const isEmpty = foo.length === 0;
    /// ```
    ExplicitLengthCheck,
    unicorn,
    pedantic,
    conditional_fix,
    config = ExplicitLengthCheck,
);

fn is_literal(expr: &Expression, value: f64) -> bool {
    matches!(expr, Expression::NumericLiteral(lit) if (lit.value - value).abs() < f64::EPSILON)
}

fn is_compare_left(expr: &BinaryExpression, op: BinaryOperator, value: f64) -> bool {
    matches!(
        expr,
        BinaryExpression {
            operator,
            left,
            ..
        } if is_literal(left, value) && op == *operator
    )
}

fn is_compare_right(expr: &BinaryExpression, op: BinaryOperator, value: f64) -> bool {
    matches!(
        expr,
        BinaryExpression {
            operator,
            right,
            ..
        } if is_literal(right, value) && op == *operator
    )
}

fn get_length_check_node<'a, 'b>(
    node: &AstNode<'a>,
    ctx: &'b LintContext<'a>,
    // (is_zero_length_check, length_check_node)
) -> Option<(bool, &'b AstNode<'a>)> {
    let parent = ctx.nodes().parent_node(node.id());

    if let AstKind::BinaryExpression(binary_expr) = parent.kind() {
        // Zero length check
        // `foo.length === 0`
        if is_compare_right(binary_expr, BinaryOperator::StrictEquality, 0.0)
            // `foo.length == 0`
                || is_compare_right(binary_expr, BinaryOperator::Equality, 0.0)
                // `foo.length < 1`
                || is_compare_right(binary_expr, BinaryOperator::LessThan, 1.0)
                // `0 === foo.length`
                || is_compare_left(binary_expr, BinaryOperator::StrictEquality, 0.0)
                // `0 == foo.length`
                || is_compare_left(binary_expr, BinaryOperator::Equality, 0.0)
                // `1 > foo.length`
                || is_compare_left(binary_expr, BinaryOperator::GreaterThan, 1.0)
        {
            return Some((true, parent));
        }
        // Non-Zero length check
        // `foo.length !== 0`
        if is_compare_right(binary_expr, BinaryOperator::StrictInequality, 0.0)
            // `foo.length != 0`
                || is_compare_right(binary_expr, BinaryOperator::Inequality, 0.0)
                // `foo.length > 0`
                || is_compare_right(binary_expr, BinaryOperator::GreaterThan, 0.0)
                // `foo.length >= 1`
                || is_compare_right(binary_expr, BinaryOperator::GreaterEqualThan, 1.0)
                // `0 !== foo.length`
                || is_compare_left(binary_expr, BinaryOperator::StrictInequality, 0.0)
                // `0 !== foo.length`
                || is_compare_left(binary_expr, BinaryOperator::Inequality, 0.0)
                // `0 < foo.length`
                || is_compare_left(binary_expr, BinaryOperator::LessThan, 0.0)
                // `1 <= foo.length`
                || is_compare_left(binary_expr, BinaryOperator::LessEqualThan, 1.0)
        {
            return Some((false, parent));
        }
        return None;
    }
    None
}

impl ExplicitLengthCheck {
    fn report<'a>(
        &self,
        ctx: &LintContext<'a>,
        node: &AstNode<'a>,
        is_zero_length_check: bool,
        static_member_expr: &StaticMemberExpression,
        auto_fix: bool,
    ) {
        let kind = node.kind();
        let check_code = if is_zero_length_check {
            if matches!(kind, AstKind::BinaryExpression(BinaryExpression{operator:BinaryOperator::StrictEquality,right,..}) if right.is_number_0())
            {
                return;
            }
            "=== 0"
        } else {
            match self.non_zero {
                NonZero::GreaterThan => {
                    if matches!(kind, AstKind::BinaryExpression(BinaryExpression{operator:BinaryOperator::GreaterThan,right,..}) if right.is_number_0())
                    {
                        return;
                    }
                    "> 0"
                }
                NonZero::NotEqual => {
                    if matches!(kind, AstKind::BinaryExpression(BinaryExpression{operator:BinaryOperator::StrictInequality,right,..}) if right.is_number_0())
                    {
                        return;
                    }
                    "!== 0"
                }
            }
        };

        let span = match node.kind() {
            AstKind::CallExpression(call) if is_boolean_call(&node.kind()) => {
                // Check if we should replace just the member expression or the whole call
                call.arguments
                    .first()
                    .and_then(|arg| arg.as_expression())
                    .filter(|expr| matches!(expr, Expression::LogicalExpression(_)))
                    .map_or_else(|| node.span(), |_| static_member_expr.span)
            }
            _ => node.span(),
        };
        let mut need_pad_start = false;
        let mut need_pad_end = false;
        let parent = ctx.nodes().parent_kind(node.id());
        let need_paren = matches!(kind, AstKind::UnaryExpression(_))
            && matches!(parent, AstKind::UnaryExpression(_) | AstKind::AwaitExpression(_));
        if span.start > 1 {
            let start = ctx.source_text().as_bytes()[span.start as usize - 1];
            need_pad_start = start.is_ascii_alphabetic() || !start.is_ascii();
        }
        if (span.end as usize) < ctx.source_text().len() {
            let end = ctx.source_text().as_bytes()[span.end as usize];
            need_pad_end = end.is_ascii_alphabetic() || !end.is_ascii();
        }

        // Pre-compute source text to avoid repeated calls
        let source_text = static_member_expr.span.source_text(ctx.source_text());

        // Use capacity hint to reduce allocations - estimate based on components
        let estimated_capacity = source_text.len() + check_code.len() + 6; // +6 for spaces and parens
        let mut fixed = String::with_capacity(estimated_capacity);

        if need_pad_start {
            fixed.push(' ');
        }
        if need_paren {
            fixed.push('(');
        }
        fixed.push_str(source_text);
        fixed.push(' ');
        fixed.push_str(check_code);
        if need_paren {
            fixed.push(')');
        }
        if need_pad_end {
            fixed.push(' ');
        }
        let property = static_member_expr.property.name;
        let help = if auto_fix {
            None
        } else {
            Some(format!("Replace `.{property}` with `.{property} {check_code}`."))
        };
        let diagnostic = if is_zero_length_check {
            zero(span, property.as_str(), check_code, help)
        } else {
            non_zero(span, property.as_str(), check_code, help)
        };
        if auto_fix {
            ctx.diagnostic_with_fix(diagnostic, |fixer| fixer.replace(span, fixed));
        } else {
            ctx.diagnostic(diagnostic);
        }
    }
}
impl Rule for ExplicitLengthCheck {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        if let AstKind::StaticMemberExpression(static_member_expr) = node.kind() {
            let StaticMemberExpression { object, property, .. } = static_member_expr;
            if property.name != "length" && property.name != "size" {
                return;
            }
            if let Expression::ThisExpression(_) = object {
                return;
            }

            if let Some((mut is_zero_length_check, length_check_node)) =
                get_length_check_node(node, ctx)
            {
                let (ancestor, is_negative) = get_boolean_ancestor(length_check_node, ctx);
                if is_negative {
                    is_zero_length_check = !is_zero_length_check;
                }
                self.report(ctx, ancestor, is_zero_length_check, static_member_expr, true);
            } else {
                let (ancestor, is_negative) = get_boolean_ancestor(node, ctx);
                if is_boolean_node(ancestor, ctx) {
                    self.report(ctx, ancestor, is_negative, static_member_expr, true);
                    return;
                }
                match ctx.nodes().parent_kind(node.id()) {
                    AstKind::LogicalExpression(LogicalExpression { operator, right, .. })
                        if *operator == LogicalOperator::And
                            || (*operator == LogicalOperator::Or
                                && !matches!(right, Expression::NumericLiteral(_))) =>
                    {
                        self.report(ctx, ancestor, is_negative, static_member_expr, false);
                    }
                    _ => {}
                }
            }
        }
    }

    fn from_configuration(value: serde_json::Value) -> Self {
        Self {
            non_zero: value
                .get(0)
                .and_then(|v| v.get("non-zero"))
                .and_then(serde_json::Value::as_str)
                .map(NonZero::from)
                .unwrap_or_default(),
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("if (foo.notLength) {}", None),
        ("if (length) {}", None),
        ("if (foo[length]) {}", None),
        (r#"if (foo["length"]) {}"#, None),
        ("foo.length === 0", None),
        ("foo.length > 0", None),
        ("const bar = foo.length", None),
        ("const bar = +foo.length", None),
        ("const x = Boolean(foo.length, foo.length)", None),
        ("const x = new Boolean(foo.length)", None),
        ("const x = NotBoolean(foo.length)", None),
        ("const length = foo.length ?? 0", None),
        ("if (foo.length ?? bar) {}", None),
        ("if (foo.length > 0) {}", None),
        ("if (foo.length > 0) {}", Some(serde_json :: json ! ([{ "non-zero" : "greater-than" }]))),
        ("if (foo.length !== 0) {}", Some(serde_json :: json ! ([{ "non-zero" : "not-equal" }]))),
        ("if (foo.length === 0) {}", None),
        ("const bar = foo.length === 0 ? 1 : 2", None),
        ("while (foo.length > 0) { foo.pop(); }", None),
        ("do { foo.pop(); } while (foo.length > 0);", None),
        ("for (; foo.length > 0; foo.pop());", None),
        ("if (foo.length !== 1) {}", None),
        ("if (foo.length > 1) {}", None),
        ("if (foo.length < 2) {}", None),
        ("const x = foo.length || 2", None),
        ("class A { a(){ if(this.length); while(!this.size || foo);}}", None),
        (
            "const totalCount = tests.reduce((count, test) => count + (test.enabled ? test.maxSize : test.size), 0)",
            None,
        ),
    ];

    let fail = vec![
        ("const x = foo.length || bar()", None),
        ("const x = foo.length || unknown", None),
        ("bar(!foo.length || foo.length)", None),
        (
            "const x = foo.length || bar()",
            Some(serde_json :: json ! ([{ "non-zero" : "not-equal" }])),
        ),
        (
            "const x = foo.length || bar()",
            Some(serde_json :: json ! ([{ "non-zero" : "greater-than" }])),
        ),
        ("const x = foo.length || bar()", None),
        ("() => foo.length && bar()", None),
        ("alert(foo.length && bar())", None),
        ("let foo = arr.length ? 'non-empty' : 'empty'", None),
        (
            "if (
				!!!(
					!foo.length &&
					foo.length == 0 &&
					foo.length < 1 &&
					0 === foo.length &&
					0 == foo.length &&
					1 > foo.length
				) ||
			10 | 	!(
			11 | 		foo.length ||
			12 | 		!!foo.length ||
			13 | 		foo.length !== 0 ||
			14 | 		foo.length != 0 ||
			15 | 		foo.length >= 1 ||
			16 | 		0 !== foo.length ||
			17 | 		0 != foo.length ||
			18 | 		0 < foo.length ||
			19 | 		1 <= foo.length
			20 | 	)
			21 | ) {}",
            None,
            None,
        ),
        (
            "Options:
			- non-zero: 'not-equal'
			Code:
			if (
				foo.length ||
				!!foo.length ||
				foo.length != 0 ||
				foo.length > 0 ||
				foo.length >= 1 ||
				0 !== foo.length ||
				0 != foo.length ||
				0 < foo.length ||
			10 | 	1 <= foo.length
			11 | ) {}",
            None,
            None,
        ),
        (
            "Options:
			- non-zero: 'not-equal'
			Code:
			const foo = { length: 123 }; if (foo.length) {}",
            None,
            None,
        ),
        ("if (foo.bar && foo.bar.length) {}", None, None),
        ("if (foo.length || foo.bar()) {}", None, None),
        ("if (!!(!!foo.length)) {}", None, None),
        ("if (!(foo.length === 0)) {}", None, None),
        ("while (foo.length >= 1) {}", None, None),
        ("do {} while (foo.length);", None, None),
        ("for (let i = 0; (bar && !foo.length); i ++) {}", None, None),
        ("const isEmpty = foo.length < 1;", None, None),
        ("bar(foo.length >= 1)", None, None),
        ("bar(!foo.length || foo.length)", None, None),
        ("const bar = void !foo.length;", None, None),
        ("const isNotEmpty = Boolean(foo.length)", None, None),
        ("const isNotEmpty = Boolean(foo.length || bar)", None, None),
        ("const isEmpty = Boolean(!foo.length)", None, None),
        ("const isEmpty = Boolean(foo.length === 0)", None, None),
        ("const isNotEmpty = !Boolean(foo.length === 0)", None, None),
        ("const isEmpty = !Boolean(!Boolean(foo.length === 0))", None, None),
        ("if (foo.size) {}", None, None),
        ("if (foo.size && bar.length) {}", None, None),
        ("function foo() {return!foo.length}", None, None),
        ("function foo() {throw!foo.length}", None, None),
        ("async function foo() {await!foo.length}", None, None),
        ("function * foo() {yield!foo.length}", None, None),
        ("function * foo() {yield*!foo.length}", None, None),
        ("delete!foo.length", None, None),
        ("typeof!foo.length", None, None),
        ("void!foo.length", None, None),
        ("a instanceof!foo.length", None, None),
        ("a in!foo.length", None, None),
        ("export default!foo.length", None, None),
        ("if(true){}else!foo.length", None, None),
        ("do!foo.length;while(true) {}", None, None),
        ("switch(foo){case!foo.length:{}}", None, None),
        ("for(const a of!foo.length);", None, None),
        ("for(const a in!foo.length);", None, None),
        (r#"<template><div v-if="foo.length"></div></template>"#, None, None),
        (
            r#"<template>
				<div>
					<div v-if="foo"></div>
					<div v-else-if="bar.length"></div>
				</div>
			</template>"#,
            None,
            None,
        ),
        (r#"<template><div v-if="foo.length"></div></template>"#, None, None),
        (
            r#"Options:
			- non-zero: 'not-equal'
			Code:
			<template><div v-if="foo.length"></div></template>"#,
            None,
            None,
        ),
        (
            r#"Options:
			- non-zero: 'greater-than'
			Code:
			<template><div v-if="foo.length"></div></template>"#,
            None,
            None,
        ),
        (r#"<template><div v-if="foo.length && bar"></div></template>"#, None, None),
        ("<script>if (foo.length) {}</script>", None, None),
        (r#"<template><div v-show="foo.length"></div></template>"#, None, None),
        (r#"<template><div :hidden="foo.length >= 1"></div></template>"#, None, None),
        (r#"<template><div @click="foo.length >= 1"></div></template>"#, None, None),
        (r#"<template><div @click="method(, foo.length >= 1)"></div></template>"#, None, None),
        (r#"<template><div v-bind:hidden="0 === foo.length"></div></template>"#, None, None),
        (r#"<template><input :disabled="Boolean(foo.length)"></template>"#, None, None),
        (
            r#"<template><custom-component :custom-property="!foo.length"></custom-component></template>"#,
            None,
            None,
        ),
    ];

    Tester::new(ExplicitLengthCheck::NAME, ExplicitLengthCheck::PLUGIN, pass, fail)
        .test_and_snapshot();
}
