use oxc_ast::{
    AstKind,
    ast::{AssignmentExpression, AssignmentTarget, ExportDefaultDeclarationKind, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, ast_util, context::LintContext, rule::Rule};

fn no_anonymous_default_export_diagnostic(span: Span, kind: ErrorNodeKind) -> OxcDiagnostic {
    let kind = match kind {
        ErrorNodeKind::Function => "function",
        ErrorNodeKind::Class => "class",
    };

    OxcDiagnostic::warn(format!("This {kind} default export is missing a name"))
        // TODO: suggest a name. https://github.com/sindresorhus/eslint-plugin-unicorn/blob/d3e4b805da31c6ed7275e2e2e770b6b0fbcf11c2/rules/no-anonymous-default-export.js#L41
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoAnonymousDefaultExport;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows anonymous functions and classes as default exports.
    ///
    /// ### Why is this bad?
    ///
    /// Naming default exports improves searchability and ensures consistent
    /// identifiers for a module’s default export in both declaration and import.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// export default class {}
    /// export default function () {}
    /// export default () => {};
    /// module.exports = class {};
    /// module.exports = function () {};
    /// module.exports = () => {};
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// export default class Foo {}
    /// export default function foo () {}
    ///
    /// const foo = () => {};
    /// export default foo;
    ///
    /// module.exports = class Foo {};
    /// module.exports = function foo () {};
    ///
    /// const foo = () => {};
    /// module.exports = foo;
    /// ```
    NoAnonymousDefaultExport,
    unicorn,
    restriction,
);

impl Rule for NoAnonymousDefaultExport {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let result = match node.kind() {
            // ESM: export default
            AstKind::ExportDefaultDeclaration(export_decl) => match &export_decl.declaration {
                ExportDefaultDeclarationKind::ClassDeclaration(class_decl)
                    if class_decl.id.is_none() =>
                {
                    Some((class_decl.span, ErrorNodeKind::Class))
                }
                ExportDefaultDeclarationKind::FunctionDeclaration(function_decl)
                    if function_decl.id.is_none() =>
                {
                    Some((function_decl.span, ErrorNodeKind::Function))
                }
                _ => {
                    export_decl.declaration.as_expression().and_then(is_anonymous_class_or_function)
                }
            },
            // CommonJS: module.exports
            AstKind::AssignmentExpression(expr)
                if is_top_expr(ctx, node) && is_common_js_export(expr) =>
            {
                is_anonymous_class_or_function(&expr.right)
            }
            _ => return,
        };

        if let Some((span, error_kind)) = result {
            ctx.diagnostic(no_anonymous_default_export_diagnostic(span, error_kind));
        }
    }
}

fn is_anonymous_class_or_function(expr: &Expression) -> Option<(Span, ErrorNodeKind)> {
    Some(match expr.get_inner_expression() {
        Expression::ClassExpression(expr) if expr.id.is_none() => (expr.span, ErrorNodeKind::Class),
        Expression::FunctionExpression(expr) if expr.id.is_none() => {
            (expr.span, ErrorNodeKind::Function)
        }
        Expression::ArrowFunctionExpression(expr) => (expr.span, ErrorNodeKind::Function),
        _ => return None,
    })
}

fn is_common_js_export(expr: &AssignmentExpression) -> bool {
    match &expr.left {
        AssignmentTarget::AssignmentTargetIdentifier(id) => id.name == "exports",
        AssignmentTarget::StaticMemberExpression(mem_expr) if !mem_expr.optional => {
            mem_expr.object.is_specific_id("module") && mem_expr.property.name == "exports"
        }
        _ => false,
    }
}

fn is_top_expr(ctx: &LintContext, node: &AstNode) -> bool {
    if !ctx.scoping().scope_flags(node.scope_id()).is_top() {
        return false;
    }

    let parent = ast_util::iter_outer_expressions(ctx.nodes(), node.id()).next();
    matches!(parent, Some(AstKind::ExpressionStatement(_)))
}

#[derive(Clone, Copy)]
enum ErrorNodeKind {
    Function,
    Class,
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"const foo = () => {}; export default foo;", None),
        (r"module.exports = class Foo {};", None),
        (r"module.exports = function foo () {};", None),
        (r"const foo = () => {}; module.exports = foo;", None),
        (("export default function named() {}"), None),
        (("export default class named {}"), None),
        (("export default []"), None),
        (("export default {}"), None),
        (("export default 1"), None),
        (("export default false"), None),
        (("export default 0n"), None),
        (("notExports = class {}"), None),
        (("notModule.exports = class {}"), None),
        (("module.notExports = class {}"), None),
        (("module.exports.foo = class {}"), None),
        (("alert(exports = class {})"), None),
        (("foo = module.exports = class {}"), None),
    ];

    let fail = vec![
        (("export default function () {}"), None),
        (("export default class {}"), None),
        (("export default () => {}"), None),
        (("export default function * () {}"), None),
        (("export default async function () {}"), None),
        (("export default async function * () {}"), None),
        (("export default async () => {}"), None),
        (("export default class {}"), None),
        (("export default class extends class {} {}"), None),
        (("export default class{}"), None),
        (("export default class {}"), None),
        (
            ("let Foo, Foo_, foo, foo_
			export default class {}"),
            None,
        ),
        (
            ("let Foo, Foo_, foo, foo_
			export default (class{})"),
            None,
        ),
        (("export default (class extends class {} {})"), None),
        (
            ("let Exports, Exports_, exports, exports_
			exports = class {}"),
            None,
        ),
        (("module.exports = class {}"), None),
        (("export default function () {}"), None),
        (("export default function* () {}"), None),
        (("export default async function* () {}"), None),
        (("export default async function*() {}"), None),
        (("export default async function *() {}"), None),
        (("export default async function   *   () {}"), None),
        (("export default async function * /* comment */ () {}"), None),
        (
            ("export default async function * // comment
			() {}"),
            None,
        ),
        (
            ("let Foo, Foo_, foo, foo_
			export default async function * () {}"),
            None,
        ),
        (
            ("let Foo, Foo_, foo, foo_
			export default (async function * () {})"),
            None,
        ),
        (
            ("let Exports, Exports_, exports, exports_
			exports = function() {}"),
            None,
        ),
        (("module.exports = function() {}"), None),
        (("export default () => {}"), None),
        (("export default async () => {}"), None),
        (("export default () => {};"), None),
        (("export default() => {}"), None),
        (("export default foo => {}"), None),
        (("export default (( () => {} ))"), None),
        (("/* comment 1 */ export /* comment 2 */ default /* comment 3 */  () => {}"), None),
        (
            ("// comment 1
			export
			// comment 2
			default
			// comment 3
			() => {}"),
            None,
        ),
        (
            ("let Foo, Foo_, foo, foo_
			export default async () => {}"),
            None,
        ),
        (
            ("let Exports, Exports_, exports, exports_
			exports = (( () => {} ))"),
            None,
        ),
        (
            ("// comment 1
			module
			// comment 2
			.exports
			// comment 3
			=
			// comment 4
			() => {};"),
            None,
        ),
        (("(( exports = (( () => {} )) ))"), None),
        (("(( module.exports = (( () => {} )) ))"), None),
        (("(( exports = (( () => {} )) ));"), None),
        (("(( module.exports = (( () => {} )) ));"), None),
        (("@decorator export default class {}"), None),
        (("export default @decorator(class {}) class extends class {} {}"), None),
        (("module.exports = @decorator(class {}) class extends class {} {}"), None),
        (("@decorator @decorator(class {}) export default class {}"), None),
        ("export default function () {}", None),
        ("export default class {}", None),
        ("export default () => {}", None),
        ("export default function * () {}", None),
        ("export default async function () {}", None),
        ("export default async function * () {}", None),
        ("export default async () => {}", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
        ("", None),
    ];

    Tester::new(NoAnonymousDefaultExport::NAME, NoAnonymousDefaultExport::PLUGIN, pass, fail)
        .test_and_snapshot();
}
