use oxc_ast::{
    AstKind,
    ast::{Argument, CallExpression, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode, ast_util::is_method_call, context::LintContext, rule::Rule,
    utils::does_expr_match_any_path,
};

fn no_array_method_this_argument_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Avoid using 'thisArg' with array iteration methods")
        .with_help("Use arrow functions or lexical scoping instead of passing 'thisArg' as a second argument to array methods like map, filter, etc.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoArrayMethodThisArgument;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows the use of the `thisArg` parameter in array iteration methods such as
    /// `map`, `filter`, `some`, `every`, and similar.
    ///
    /// ### Why is this bad?
    ///
    /// The `thisArg` parameter makes code harder to understand and reason about. Instead,
    /// prefer arrow functions or bind explicitly in a clearer way. Arrow functions inherit
    /// `this` from the lexical scope, which is more intuitive and less error-prone.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// array.map(function(x) { return x + this.y }, this);
    /// array.filter(function(x) { return x !== this.value }, this);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// array.map(x => x + this.y);
    /// array.filter(x => x !== this.value);
    /// const self = this;
    /// array.map(function(x) { return x + self.y });
    /// ```
    NoArrayMethodThisArgument,
    unicorn,
    style,
    pending
);

impl Rule for NoArrayMethodThisArgument {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else { return };

        check_array_prototype_methods(call_expr, ctx);
        check_array_from(call_expr, ctx);
    }
}

fn check_array_prototype_methods(call_expr: &CallExpression, ctx: &LintContext) {
    if !is_method_call(
        call_expr,
        None,
        Some(&[
            "every",
            "filter",
            "find",
            "findLast",
            "findIndex",
            "findLastIndex",
            "flatMap",
            "forEach",
            "map",
            "some",
        ]),
        Some(2),
        Some(2),
    ) || call_expr
        .arguments
        .first()
        .is_some_and(|arg| arg.as_expression().is_none_or(|expr| is_node_not_function(expr)))
        || call_expr.arguments.get(1).is_some_and(|arg| matches!(arg, Argument::SpreadElement(_)))
        || does_expr_match_any_path(&call_expr.callee, IGNORED)
    {
        return;
    }

    ctx.diagnostic(no_array_method_this_argument_diagnostic(
        call_expr.arguments.first().map_or(call_expr.span, GetSpan::span),
    ));
}

fn check_array_from(call_expr: &CallExpression, ctx: &LintContext) {
    if !is_method_call(call_expr, Some(&["Array"]), Some(&["from", "fromAsync"]), Some(3), Some(3))
        || call_expr.arguments.first().is_some_and(|arg| matches!(arg, Argument::SpreadElement(_)))
        || call_expr.arguments.get(2).is_some_and(|arg| matches!(arg, Argument::SpreadElement(_)))
        || call_expr
            .arguments
            .get(1)
            .is_some_and(|arg| arg.as_expression().is_none_or(|expr| is_node_not_function(expr)))
    {
        return;
    }

    ctx.diagnostic(no_array_method_this_argument_diagnostic(
        call_expr.arguments.get(2).map_or(call_expr.span, GetSpan::span),
    ));
}

fn is_node_not_function(expr: &Expression) -> bool {
    match expr {
        Expression::ArrayExpression(_)
        | Expression::BinaryExpression(_)
        | Expression::ClassExpression(_)
        | Expression::NullLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::TemplateLiteral(_)
        | Expression::UnaryExpression(_)
        | Expression::UpdateExpression(_)
        | Expression::AssignmentExpression(_)
        | Expression::AwaitExpression(_)
        | Expression::NewExpression(_)
        | Expression::TaggedTemplateExpression(_)
        | Expression::ThisExpression(_) => true,
        Expression::Identifier(ident) if ident.name == "undefined" => true,
        Expression::CallExpression(call_expr) => {
            !is_method_call(call_expr, None, Some(&["bind"]), None, None)
        }
        _ => false,
    }
}

const IGNORED: &[&[&str]] = &[
    &["lodash", "every"],
    &["_", "every"],
    &["underscore", "every"],
    &["lodash", "filter"],
    &["_", "filter"],
    &["underscore", "filter"],
    &["Vue", "filter"],
    &["R", "filter"],
    &["lodash", "find"],
    &["_", "find"],
    &["underscore", "find"],
    &["R", "find"],
    &["lodash", "findLast"],
    &["_", "findLast"],
    &["underscore", "findLast"],
    &["R", "findLast"],
    &["lodash", "findIndex"],
    &["_", "findIndex"],
    &["underscore", "findIndex"],
    &["R", "findIndex"],
    &["lodash", "findLastIndex"],
    &["_", "findLastIndex"],
    &["underscore", "findLastIndex"],
    &["R", "findLastIndex"],
    &["lodash", "flatMap"],
    &["_", "flatMap"],
    &["lodash", "forEach"],
    &["_", "forEach"],
    &["React", "Children", "forEach"],
    &["Children", "forEach"],
    &["R", "forEach"],
    &["lodash", "map"],
    &["_", "map"],
    &["underscore", "map"],
    &["React", "Children", "map"],
    &["Children", "map"],
    &["jQuery", "map"],
    &["$", "map"],
    &["R", "map"],
    &["lodash", "some"],
    &["_", "some"],
];

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("array.unknownMethod(() => {}, thisArgument)", None),
        ("new array.map(() => {}, thisArgument)", None),
        ("Array.unknownMethod(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("new Array.from(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("NotArray.from(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("new Array.fromAsync(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("NotArray.fromAsync(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("array.map()", None),
        ("array.map(() => {},)", None),
        ("array.map(() => {}, ...thisArgument)", None),
        ("array.map(...() => {}, thisArgument)", None),
        ("array.map(() => {}, thisArgument, extraArgument)", None),
        ("Array.from()", None),
        ("Array.from(iterableOrArrayLike)", None),
        ("Array.from(iterableOrArrayLike, () => {},)", None),
        ("Array.from(iterableOrArrayLike, () => {}, ...thisArgument)", None),
        ("Array.from(iterableOrArrayLike, ...() => {}, thisArgument)", None),
        ("Array.from(...iterableOrArrayLike, () => {}, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, () => {}, thisArgument, extraArgument)", None),
        ("Array.fromAsync()", None),
        ("Array.fromAsync(iterableOrArrayLike)", None),
        ("Array.fromAsync(iterableOrArrayLike, () => {},)", None),
        ("Array.fromAsync(iterableOrArrayLike, () => {}, ...thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, ...() => {}, thisArgument)", None),
        ("Array.fromAsync(...iterableOrArrayLike, () => {}, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, () => {}, thisArgument, extraArgument)", None),
        ("lodash.every(array, () => {})", None),
        ("lodash.find(array, () => {})", None),
        ("jQuery.map(array, () => {})", None),
        ("$.map(array, () => {})", None),
        ("React.Children.map(children, () => {})", None),
        ("Children.map(children, () => {})", None),
        ("React.Children.forEach(children, () => {})", None),
        ("Children.forEach(children, () => {})", None),
        (r#"Vue.filter("capitalize", () => {})"#, None),
        ("R.filter(() => {}, [])", None),
        ("R.find(() => {}, [])", None),
        ("R.findIndex(() => {}, [])", None),
        ("R.forEach(() => {}, [])", None),
        ("R.map(() => {}, [])", None),
        (r#"$( "li" ).filter( ":nth-child(2n)" ).css( "background-color", "red" );"#, None),
        (r#"$( "li.item-ii" ).find( "li" ).css( "background-color", "red" );"#, None),
        ("array.map(new Callback, thisArgument)", None),
        ("array.map(1, thisArgument)", None),
        ("async () => array.map(await callback, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, new Callback, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, new Callback, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, 1, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, 1, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, await callback, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, await callback, thisArgument)", None),
    ];

    let fail = vec![
        ("array.every(() => {}, thisArgument)", None),
        ("array.filter(() => {}, thisArgument)", None),
        ("array.find(() => {}, thisArgument)", None),
        ("array.findIndex(() => {}, thisArgument)", None),
        ("array.findLast(() => {}, thisArgument)", None),
        ("array.findLastIndex(() => {}, thisArgument)", None),
        ("array.flatMap(() => {}, thisArgument)", None),
        ("array.forEach(() => {}, thisArgument)", None),
        ("array.map(() => {}, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, () => {}, thisArgument)", None),
        ("array.map(() => {}, thisArgument,)", None),
        ("array.map(() => {}, (0, thisArgument),)", None),
        ("Array.from(iterableOrArrayLike, () => {}, thisArgument,)", None),
        ("Array.fromAsync(iterableOrArrayLike, () => {}, thisArgument,)", None),
        ("array.map(() => {}, thisArgumentHasSideEffect())", None),
        ("Array.from(iterableOrArrayLike, () => {}, thisArgumentHasSideEffect())", None),
        ("Array.fromAsync(iterableOrArrayLike, () => {}, thisArgumentHasSideEffect())", None),
        ("array.map(callback, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, callback, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, callback, thisArgument)", None),
        ("array.map(callback, (0, thisArgument))", None),
        ("Array.from(iterableOrArrayLike, callback, (0, thisArgument))", None),
        ("Array.fromAsync(iterableOrArrayLike, callback, (0, thisArgument))", None),
        ("array.map(function () {}, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, function () {}, thisArgument)", None),
        ("array.map(function callback () {}, thisArgument)", None),
        ("Array.from(iterableOrArrayLike, function callback () {}, thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, function callback () {}, thisArgument)", None),
        ("array.map( foo as bar, (( thisArgument )),)", None),
        ("Array.from(iterableOrArrayLike, foo as bar, (( thisArgument )),)", None),
        ("Array.fromAsync(iterableOrArrayLike, foo as bar, (( thisArgument )),)", None),
        ("array.map( (( foo as bar )), (( thisArgument )),)", None),
        ("Array.from(iterableOrArrayLike, (( foo as bar )), (( thisArgument )),)", None),
        ("Array.fromAsync(iterableOrArrayLike, (( foo as bar )), (( thisArgument )),)", None),
        ("array.map( (( 0, callback )), (( thisArgument )),)", None),
        ("Array.from(iterableOrArrayLike, (( 0, callback )), (( thisArgument )),)", None),
        ("Array.fromAsync(iterableOrArrayLike, (( 0, callback )), (( thisArgument )),)", None),
        ("array.map((0, () => {}), thisArgument)", None),
        ("Array.from(iterableOrArrayLike, (0, () => {}), thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, (0, () => {}), thisArgument)", None),
        ("array.map(callback.bind(foo), thisArgument)", None),
        ("Array.from(iterableOrArrayLike, callback.bind(foo), thisArgument)", None),
        ("Array.fromAsync(iterableOrArrayLike, callback.bind(foo), thisArgument)", None),
        ("array?.map(() => {}, thisArgument)", None),
        ("array?.map(() => {}, thisArgumentHasSideEffect())", None),
    ];

    Tester::new(NoArrayMethodThisArgument::NAME, NoArrayMethodThisArgument::PLUGIN, pass, fail)
        .test_and_snapshot();
}
