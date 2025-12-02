use oxc_ast::{
    AstKind,
    ast::{Argument, CallExpression, Expression, NewExpression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule, utils::BUILT_IN_ERRORS};

fn missing_message(ctor_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Pass a message to the {ctor_name:1} constructor."))
        .with_label(span)
}

fn empty_message(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Error message should not be an empty string.").with_label(span)
}

fn not_string(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Error message should be a string.").with_label(span)
}

#[derive(Default, Debug, Clone)]
pub struct ErrorMessage;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces providing a `message` when creating built-in `Error` objects to
    /// improve readability and debugging.
    ///
    /// ### Why is this bad?
    ///
    /// Throwing an `Error` without a message, like `throw new Error()`, provides no context
    /// on what went wrong, making debugging harder. A clear error message improves
    /// code clarity and helps developers quickly identify issues.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// throw Error()
    /// throw new TypeError()
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// throw new Error('Unexpected token')
    /// throw new TypeError('Number expected')
    /// ```
    ErrorMessage,
    unicorn,
    style
);

impl Rule for ErrorMessage {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (callee, span, args) = match node.kind() {
            AstKind::NewExpression(NewExpression {
                callee: Expression::Identifier(id),
                span,
                arguments,
                ..
            })
            | AstKind::CallExpression(CallExpression {
                callee: Expression::Identifier(id),
                span,
                arguments,
                ..
            }) => (id, *span, arguments),
            _ => return,
        };

        if !BUILT_IN_ERRORS.contains(&callee.name.as_str()) {
            return;
        }

        // If there is `SpreadElement` before message
        if matches!(args.first(), Some(Argument::SpreadElement(_))) {
            return;
        }

        let constructor_name = &callee.name;
        let message_argument_idx = usize::from(callee.name == "AggregateError");
        let message_argument = args.get(message_argument_idx);

        let Some(arg) = message_argument else {
            return ctx.diagnostic(missing_message(constructor_name, span));
        };

        let diagnostic = match arg {
            Argument::ArrayExpression(array_expr) => not_string(array_expr.span),
            Argument::ObjectExpression(object_expr) => not_string(object_expr.span),
            Argument::StringLiteral(lit) if lit.value.is_empty() => empty_message(lit.span),
            Argument::TemplateLiteral(template_lit)
                if template_lit.span.source_text(ctx.source_text()).len() == 2 =>
            {
                empty_message(template_lit.span)
            }
            _ => return,
        };

        ctx.diagnostic(diagnostic);
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("throw new Error('error')", None),
        ("throw new TypeError('error')", None),
        ("throw new MyCustomError('error')", None),
        ("throw new MyCustomError()", None),
        ("throw generateError()", None),
        ("throw foo()", None),
        ("throw err", None),
        ("throw 1", None),
        ("new Error(\"message\", 0, 0)", None),
        ("new Error(foo)", None),
        ("new Error(...foo)", None),
        ("new AggregateError(errors, \"message\")", None),
        ("new NotAggregateError(errors)", None),
        ("new AggregateError(...foo)", None),
        ("new AggregateError(...foo, \"\")", None),
        ("new AggregateError(errors, ...foo)", None),
        ("new AggregateError(errors, message, \"\")", None),
        ("new AggregateError(\"\", message, \"\")", None),
    ];

    let fail = vec![
        ("throw new Error()", None),
        ("throw Error()", None),
        ("throw new Error('')", None),
        ("throw new Error(``)", None),
        ("const foo = new TypeError()", None),
        ("const foo = new SyntaxError()", None),
        ("throw new Error([])", None),
        ("throw new Error([foo])", None),
        ("throw new Error({})", None),
        ("throw new Error({foo})", None),
        ("const error = new RangeError;", None),
        ("new AggregateError(errors)", None),
        ("AggregateError(errors)", None),
        ("new AggregateError(errors, \"\")", None),
        ("new AggregateError(errors, ``)", None),
        ("new AggregateError(errors, \"\", extraArgument)", None),
        ("new AggregateError(errors, [])", None),
        ("new AggregateError(errors, [foo])", None),
        ("new AggregateError(errors, {})", None),
        ("new AggregateError(errors, {foo})", None),
        ("const error = new AggregateError;", None),
        ("throw new Error()", None, None),
        ("throw Error()", None, None),
        ("throw new Error('')", None, None),
        (r#"throw new Error(\`\`)"#, None, None),
        (
            "const err = new Error();
			throw err;",
            None,
            None,
        ),
        (
            "let err = 1;
			err = new Error();
			throw err;",
            None,
            None,
        ),
        (
            "let err = new Error();
			err = 1;
			throw err;",
            None,
            None,
        ),
        ("const foo = new TypeError()", None, None),
        ("const foo = new SyntaxError()", None, None),
        (
            "const errorMessage = Object.freeze({errorMessage: 1}).errorMessage;
			throw new Error(errorMessage)",
            None,
            None,
        ),
        ("throw new Error([])", None, None),
        ("throw new Error([foo])", None, None),
        ("throw new Error([0][0])", None, None),
        ("throw new Error({})", None, None),
        ("throw new Error({foo})", None, None),
        ("throw new Error({foo: 0}.foo)", None, None),
        ("throw new Error(lineNumber=2)", None, None),
        ("const error = new RangeError;", None, None),
        ("throw Object.assign(new Error(), {foo})", None, None),
        ("new AggregateError(errors)", None, None),
        ("AggregateError(errors)", None, None),
        (r#"new AggregateError(errors, "")"#, None, None),
        (r#"new AggregateError(errors, \`\`)"#, None, None),
        (r#"new AggregateError(errors, "", extraArgument)"#, None, None),
        (
            "const errorMessage = Object.freeze({errorMessage: 1}).errorMessage;
			throw new AggregateError(errors, errorMessage)",
            None,
            None,
        ),
        ("new AggregateError(errors, [])", None, None),
        ("new AggregateError(errors, [foo])", None, None),
        ("new AggregateError(errors, [0][0])", None, None),
        ("new AggregateError(errors, {})", None, None),
        ("new AggregateError(errors, {foo})", None, None),
        ("new AggregateError(errors, {foo: 0}.foo)", None, None),
        ("new AggregateError(errors, lineNumber=2)", None, None),
        ("const error = new AggregateError;", None, None),
        ("new SuppressedError(error, suppressed,)", None, None),
        ("new SuppressedError(error,)", None, None),
        ("new SuppressedError()", None, None),
        ("SuppressedError(error, suppressed,)", None, None),
        ("SuppressedError(error,)", None, None),
        ("SuppressedError()", None, None),
        (r#"new SuppressedError(error, suppressed, "")"#, None, None),
        (r#"new SuppressedError(error, suppressed, \`\`)"#, None, None),
        (r#"new SuppressedError(error, suppressed, "", options)"#, None, None),
        (
            "const errorMessage = Object.freeze({errorMessage: 1}).errorMessage;
			throw new SuppressedError(error, suppressed, errorMessage)",
            None,
            None,
        ),
        ("new SuppressedError(error, suppressed, [])", None, None),
        ("new SuppressedError(error, suppressed, [foo])", None, None),
        ("new SuppressedError(error, suppressed, [0][0])", None, None),
        ("new SuppressedError(error, suppressed, {})", None, None),
        ("new SuppressedError(error, suppressed, {foo})", None, None),
        ("new SuppressedError(error, suppressed, {foo: 0}.foo)", None, None),
        ("new SuppressedError(error, suppressed, lineNumber=2)", None, None),
        ("const error = new SuppressedError;", None, None),
    ];

    Tester::new(ErrorMessage::NAME, ErrorMessage::PLUGIN, pass, fail).test_and_snapshot();
}
