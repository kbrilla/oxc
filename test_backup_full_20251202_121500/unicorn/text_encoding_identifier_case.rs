use oxc_ast::{AstKind, ast::JSXAttributeName};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::NodeId;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule};

fn text_encoding_identifier_case_diagnostic(
    span: Span,
    good_encoding: &str,
    bad_encoding: &str,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Prefer `{good_encoding}` over `{bad_encoding}`.")).with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct TextEncodingIdentifierCase;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule enforces consistent casing for text encoding identifiers, specifically:
    /// - `'utf8'` instead of `'UTF-8'` or `'utf-8'`
    /// - `'ascii'` instead of `'ASCII'`
    ///
    /// ### Why is this bad?
    ///
    /// Inconsistent casing of encoding identifiers reduces code readability and
    /// can lead to subtle confusion across a codebase. Although casing is not
    /// strictly enforced by ECMAScript or Node.js, using lowercase is the
    /// conventional and widely recognized style.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// import fs from 'node:fs/promises';
    /// async function bad() {
    ///   await fs.readFile(file, 'UTF-8');
    ///   await fs.readFile(file, 'ASCII');
    ///   const string = buffer.toString('utf-8');
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// import fs from 'node:fs/promises';
    /// async function good() {
    ///   await fs.readFile(file, 'utf8');
    ///   await fs.readFile(file, 'ascii');
    ///   const string = buffer.toString('utf8');
    /// }
    /// ```
    TextEncodingIdentifierCase,
    unicorn,
    style,
    fix
);

impl Rule for TextEncodingIdentifierCase {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (s, span) = match node.kind() {
            AstKind::StringLiteral(string_lit) => (string_lit.value.as_str(), string_lit.span),
            AstKind::JSXText(jsx_text) => (jsx_text.value.as_str(), jsx_text.span),
            _ => return,
        };
        if s == "utf-8" && is_jsx_meta_elem_with_charset_attr(node.id(), ctx) {
            return;
        }
        let replacement = if s.eq_ignore_ascii_case("utf8") || s.eq_ignore_ascii_case("utf-8") {
            "utf8"
        } else if s.eq_ignore_ascii_case("ascii") {
            "ascii"
        } else {
            return;
        };
        if replacement != s {
            ctx.diagnostic_with_fix(
                text_encoding_identifier_case_diagnostic(span, replacement, s),
                |fixer| fixer.replace(Span::new(span.start + 1, span.end - 1), replacement),
            );
        }
    }
}

fn is_jsx_meta_elem_with_charset_attr(id: NodeId, ctx: &LintContext) -> bool {
    let parent = ctx.nodes().parent_node(id);
    let AstKind::JSXAttribute(jsx_attr) = parent.kind() else {
        return false;
    };
    let JSXAttributeName::Identifier(ident) = &jsx_attr.name else {
        return false;
    };
    if !ident.name.eq_ignore_ascii_case("charset") {
        return false;
    }
    let AstKind::JSXOpeningElement(opening_elem) = ctx.nodes().parent_kind(parent.id()) else {
        return false;
    };
    opening_elem
        .name
        .get_identifier_name()
        .is_some_and(|tag_name| tag_name.eq_ignore_ascii_case("meta"))
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"`UTF-8`", None),
        (r#""utf8""#, None),
        (r#""utf+8""#, None),
        (r#""   utf8   ""#, None),
        ("\'utf8\'", None),
        (r#""\\u0055tf8""#, None),
        (r"const ASCII = 1", None),
        (r"const UTF8 = 1", None),
        (r#"<meta charset="utf-8" />"#, None),
        (r#"<META CHARSET="utf-8" />"#, None),
    ];

    let fail = vec![
        (r#""UTF-8""#, None),
        (r#""utf-8""#, None),
        (r"'utf-8'", None),
        (r#""Utf8""#, None),
        (r#""ASCII""#, None),
        (r#"fs.readFile?.(file, "UTF-8")"#, None),
        (r#"fs?.readFile(file, "UTF-8")"#, None),
        (r#"readFile(file, "UTF-8")"#, None),
        (r#"fs.readFile(...file, "UTF-8")"#, None),
        (r#"new fs.readFile(file, "UTF-8")"#, None),
        (r#"fs.readFile(file, {encoding: "UTF-8"})"#, None),
        (r#"fs.readFile("UTF-8")"#, None),
        (r#"fs.readFile(file, "UTF-8", () => {})"#, None),
        (r#"fs.readFileSync(file, "UTF-8")"#, None),
        (r#"fs[readFile](file, "UTF-8")"#, None),
        (r#"fs["readFile"](file, "UTF-8")"#, None),
        (r#"await fs.readFile(file, "UTF-8",)"#, None),
        (r#"fs.promises.readFile(file, "UTF-8",)"#, None),
        (r#"whatever.readFile(file, "UTF-8",)"#, None),
        (r#"<not-meta charset="utf-8" />"#, None),
        (r#"<meta not-charset="utf-8" />"#, None),
        (r#"<meta charset="ASCII" />"#, None),
        (r#"<META CHARSET="ASCII" />"#, None),
        ("'utf-8'", None),
        (
            r#"Options:
			- withDash: true
			Code:
			"UTF-8";"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			"UTF8";"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			"utf8";"#,
            None,
        ),
        (
            "Options:
			- withDash: true
			Code:
			'utf8';",
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			"Utf8";"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			"ASCII";"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			fs.readFile(file, "utf8",);"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			whatever.readFile(file, "UTF8",)"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<meta charset="ASCII" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<meta charset="ASCII" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<META CHARSET="ASCII" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<META CHARSET="ASCII" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<meta charset="utf8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<meta charset="utf8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<meta charset="UTF-8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<meta charset="UTF-8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<form acceptCharset="utf8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<form acceptCharset="utf8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<form accept-charset="UTF-8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<form accept-charset="UTF-8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			new TextDecoder("UTF-8")"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			new TextDecoder("UTF-8")"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			new TextDecoder("UTF-8", options)"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			new TextDecoder("UTF-8", options)"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<not-meta charset="utf8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: true
			Code:
			<not-meta notCharset="utf8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<not-meta charset="utf-8" />"#,
            None,
        ),
        (
            r#"Options:
			- withDash: false
			Code:
			<not-meta notCharset="utf-8" />"#,
            None,
        ),
    ];

    Tester::new(TextEncodingIdentifierCase::NAME, TextEncodingIdentifierCase::PLUGIN, pass, fail)
        .test_and_snapshot();
}
