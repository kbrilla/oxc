use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule};

fn empty_brace_spaces_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("No spaces inside empty pair of braces allowed")
        .with_help("There should be no spaces or new lines inside a pair of empty braces as it affects the overall readability of the code.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct EmptyBraceSpaces;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Removes the extra spaces or new line characters inside a pair of braces
    /// that does not contain additional code. This ensures that braces are clean
    /// and do not contain unnecessary spaces or newlines.
    ///
    /// ### Why is this bad?
    ///
    /// Extra spaces inside braces can negatively impact the readability of the code.
    /// Keeping braces clean and free of unnecessary characters improves consistency and
    /// makes the code easier to understand and maintain.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const a = {  };
    /// class A {
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const a = {};
    /// class A {}
    /// ```
    EmptyBraceSpaces,
    unicorn,
    style,
    fix
);

impl Rule for EmptyBraceSpaces {
    #[expect(clippy::cast_possible_truncation)]
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (is_empty_body, span) = match node.kind() {
            AstKind::StaticBlock(static_block) => {
                let span = static_block.span;

                if static_block.body.is_empty() && !ctx.has_comments_between(span) {
                    // Skip the first 6 chars (static block prefix)
                    let static_block_src = &span.source_text(ctx.source_text())[6..];
                    let left_curly_brace = static_block_src.find('{').unwrap();
                    let static_block_body = &static_block_src[left_curly_brace..];

                    let whitespace_count =
                        static_block_body.chars().take_while(|c| c.is_whitespace()).count();
                    let static_leading_count = (whitespace_count + left_curly_brace + 8) as u32;

                    if span.end - span.start > static_leading_count {
                        ctx.diagnostic_with_fix(empty_brace_spaces_diagnostic(span), |fixer| {
                            fixer.replace(span, "static {}")
                        });
                    }
                }

                return;
            }
            AstKind::ObjectExpression(obj) => (obj.properties.is_empty(), obj.span),
            AstKind::FunctionBody(fb) => (fb.is_empty(), fb.span),
            AstKind::Class(class) => (class.body.body.is_empty(), class.body.span),
            AstKind::BlockStatement(block_stmt) => (block_stmt.body.is_empty(), block_stmt.span),
            _ => return,
        };

        if is_empty_body && span.end - span.start > 2 && !ctx.has_comments_between(span) {
            ctx.diagnostic_with_fix(empty_brace_spaces_diagnostic(span), |fixer| {
                fixer.replace(span, "{}")
            });
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"{}", None),
        (r"function foo(){}", None),
        (r"if(foo) {}", None),
        (r"if(foo) {} else if (bar) {}", None),
        (r"if(foo) {} else {}", None),
        (r"for(;;){}", None),
        (r"for(foo in bar){}", None),
        (r"for(foo of bar){}", None),
        (r"switch (foo) {case bar: {}}", None),
        (r"switch (foo) {default: {}}", None),
        (r"try {} catch(foo){}", None),
        (r"try {} catch(foo){}", None),
        (r"try {} catch(foo){} finally {}", None),
        (r"do {} while (foo)", None),
        (r"while (foo){}", None),
        (r"foo = () => {}", None),
        (r"foo = function (){}", None),
        (r"function foo(){}", None),
        (r"foo = {}", None),
        (r"class Foo {bar() {}}", None),
        (r"foo = class {bar() {}}", None),
        (r"class Foo {static  {}}", None),
        (r"class Foo {}", None),
        (r"foo = class {}", None),
        (r"{/* comment */}", None),
        (r"function foo(){/* comment */}", None),
        (r"if(foo) {/* comment */}", None),
        (r"if(foo) {} else if (bar) {/* comment */}", None),
        (r"if(foo) {} else {/* comment */}", None),
        (r"for(;;){/* comment */}", None),
        (r"for(foo in bar){/* comment */}", None),
        (r"for(foo of bar){/* comment */}", None),
        (r"switch (foo) {case bar: {/* comment */}}", None),
        (r"switch (foo) {default: {/* comment */}}", None),
        (r"try {/* comment */} catch(foo){}", None),
        (r"try {} catch(foo){/* comment */}", None),
        (r"try {} catch(foo){} finally {/* comment */}", None),
        (r"do {/* comment */} while (foo)", None),
        (r"while (foo){/* comment */}", None),
        (r"foo = () => {/* comment */}", None),
        (r"foo = function (){/* comment */}", None),
        (r"function foo(){/* comment */}", None),
        (r"foo = {/* comment */}", None),
        (r"class Foo {bar() {/* comment */}}", None),
        (r"foo = class {bar() {/* comment */}}", None),
        (r"class Foo {static  {/* comment */}}", None),
        (r"class Foo {/* comment */}", None),
        (r"foo = class {/* comment */}", None),
        ("{\n\t// comment \n}", None),
        ("function foo(){\n\t// comment \n}", None),
        ("if(foo) {\n\t// comment \n}", None),
        ("if(foo) {} else if (bar) {\n\t// comment \n}", None),
        ("if(foo) {} else {\n\t// comment \n}", None),
        ("for(;;){\n\t// comment \n}", None),
        ("for(foo in bar){\n\t// comment \n}", None),
        ("for(foo of bar){\n\t// comment \n}", None),
        ("switch (foo) {case bar: {\n\t// comment \n}}", None),
        ("switch (foo) {default: {\n\t// comment \n}}", None),
        ("try {\n\t// comment \n} catch(foo){}", None),
        ("try {} catch(foo){\n\t// comment \n}", None),
        ("try {} catch(foo){} finally {\n\t// comment \n}", None),
        ("do {\n\t// comment \n} while (foo)", None),
        ("while (foo){\n\t// comment \n}", None),
        ("foo = () => {\n\t// comment \n}", None),
        ("foo = function (){\n\t// comment \n}", None),
        ("function foo(){\n\t// comment \n}", None),
        ("foo = {\n\t// comment \n}", None),
        ("class Foo {bar() {\n\t// comment \n}}", None),
        ("foo = class {bar() {\n\t// comment \n}}", None),
        ("class Foo {static  {\n\t// comment \n}}", None),
        ("class Foo {\n\t// comment \n}", None),
        ("foo = class {\n\t// comment \n}", None),
        (r"{unicorn}", None),
        (r"function foo(){unicorn}", None),
        (r"if(foo) {unicorn}", None),
        (r"if(foo) {} else if (bar) {unicorn}", None),
        (r"if(foo) {} else {unicorn}", None),
        (r"for(;;){unicorn}", None),
        (r"for(foo in bar){unicorn}", None),
        (r"for(foo of bar){unicorn}", None),
        (r"switch (foo) {case bar: {unicorn}}", None),
        (r"switch (foo) {default: {unicorn}}", None),
        (r"try {unicorn} catch(foo){}", None),
        (r"try {} catch(foo){unicorn}", None),
        (r"try {} catch(foo){} finally {unicorn}", None),
        (r"do {unicorn} while (foo)", None),
        (r"while (foo){unicorn}", None),
        (r"foo = () => {unicorn}", None),
        (r"foo = function (){unicorn}", None),
        (r"function foo(){unicorn}", None),
        (r"foo = {unicorn}", None),
        (r"class Foo {bar() {unicorn}}", None),
        (r"foo = class {bar() {unicorn}}", None),
        (r"class Foo {static  {unicorn}}", None),
        (r"class Foo {bar() {}}", None),
        (r"foo = class {bar() {}}", None),
        (r"with (foo) {}", None),
        (r"switch (foo) {   }", None),
        (r"const {   } = foo", None),
        (r#"import {   } from "foo""#, None),
    ];

    let fail = vec![
        (r"{ }", None),
        (r"function foo(){ }", None),
        (r"if(foo) { }", None),
        (r"if(foo) {} else if (bar) { }", None),
        (r"if(foo) {} else { }", None),
        (r"for(;;){ }", None),
        (r"for(foo in bar){ }", None),
        (r"for(foo of bar){ }", None),
        (r"switch (foo) {case bar: { }}", None),
        (r"switch (foo) {default: { }}", None),
        (r"try { } catch(foo){}", None),
        (r"try {} catch(foo){ }", None),
        (r"try {} catch(foo){} finally { }", None),
        (r"do { } while (foo)", None),
        (r"while (foo){ }", None),
        (r"foo = () => { }", None),
        (r"foo = function (){ }", None),
        (r"function foo(){ }", None),
        (r"foo = { }", None),
        (r"class Foo {bar() { }}", None),
        (r"foo = class {bar() { }}", None),
        (r"class Foo {static  { }}", None),
        (r"class Foo { }", None),
        (r"foo = class { }", None),
        ("{\t}", None),
        ("function foo(){\t}", None),
        ("if(foo) {\t}", None),
        ("if(foo) {} else if (bar) {\t}", None),
        ("if(foo) {} else {\t}", None),
        ("for(;;){\t}", None),
        ("for(foo in bar){\t}", None),
        ("for(foo of bar){\t}", None),
        ("switch (foo) {case bar: {\t}}", None),
        ("switch (foo) {default: {\t}}", None),
        ("try {\t} catch(foo){}", None),
        ("try {} catch(foo){\t}", None),
        ("try {} catch(foo){} finally {\t}", None),
        ("do {\t} while (foo)", None),
        ("while (foo){\t}", None),
        ("foo = () => {\t}", None),
        ("foo = () => {\t}", None),
        ("foo = function (){\t}", None),
        ("function foo(){\t}", None),
        ("foo = {\t}", None),
        ("class Foo {bar() {\t}}", None),
        ("foo = class {bar() {\t}}", None),
        ("class Foo {static  {\t}}", None),
        ("class Foo {\t}", None),
        ("foo = class {\t}", None),
        ("{ \t \t }", None),
        ("function foo(){ \t \t }", None),
        ("if(foo) { \t \t }", None),
        ("if(foo) {} else if (bar) { \t \t }", None),
        ("if(foo) {} else { \t \t }", None),
        ("for(;;){ \t \t }", None),
        ("for(foo in bar){ \t \t }", None),
        ("for(foo of bar){ \t \t }", None),
        ("switch (foo) {case bar: { \t \t }}", None),
        ("switch (foo) {default: { \t \t }}", None),
        ("try { \t \t } catch(foo){}", None),
        ("try {} catch(foo){ \t \t }", None),
        ("try {} catch(foo){} finally { \t \t }", None),
        ("do { \t \t } while (foo)", None),
        ("while (foo){ \t \t }", None),
        ("foo = () => { \t \t }", None),
        ("foo = function (){ \t \t }", None),
        ("function foo(){ \t \t }", None),
        ("foo = { \t \t }", None),
        ("class Foo {bar() { \t \t }}", None),
        ("foo = class {bar() { \t \t }}", None),
        ("class Foo {static  { \t \t }}", None),
        ("class Foo { \t \t }", None),
        ("foo = class { \t \t }", None),
        ("{\n\n}", None),
        ("function foo(){\n\n}", None),
        ("if(foo) {\n\n}", None),
        ("if(foo) {} else if (bar) {\n\n}", None),
        ("if(foo) {} else {\n\n}", None),
        ("for(;;){\n\n}", None),
        ("for(foo in bar){\n\n}", None),
        ("for(foo of bar){\n\n}", None),
        ("switch (foo) {case bar: {\n\n}}", None),
        ("switch (foo) {default: {\n\n}}", None),
        ("try {\n\n} catch(foo){}", None),
        ("try {} catch(foo){\n\n}", None),
        ("try {} catch(foo){} finally {\n\n}", None),
        ("do {\n\n} while (foo)", None),
        ("while (foo){\n\n}", None),
        ("foo = () => {\n\n}", None),
        ("foo = function (){\n\n}", None),
        ("function foo(){\n\n}", None),
        ("foo = {\n\n}", None),
        ("class Foo {bar() {\n\n}}", None),
        ("foo = class {bar() {\n\n}}", None),
        ("class Foo {static  {\n\n}}", None),
        ("class Foo {\n\n}", None),
        ("foo = class {\n\n}", None),
        ("{\r\n}", None),
        ("function foo(){\r\n}", None),
        ("if(foo) {\r\n}", None),
        ("if(foo) {} else if (bar) {\r\n}", None),
        ("if(foo) {} else {\r\n}", None),
        ("for(;;){\r\n}", None),
        ("for(foo in bar){\r\n}", None),
        ("for(foo of bar){\r\n}", None),
        ("switch (foo) {case bar: {\r\n}}", None),
        ("switch (foo) {default: {\r\n}}", None),
        ("try {\r\n} catch(foo){}", None),
        ("try {} catch(foo){\r\n}", None),
        ("try {} catch(foo){} finally {\r\n}", None),
        ("do {\r\n} while (foo)", None),
        ("while (foo){\r\n}", None),
        ("foo = () => {\r\n}", None),
        ("foo = function (){\r\n}", None),
        ("function foo(){\r\n}", None),
        ("foo = {\r\n}", None),
        ("class Foo {bar() {\r\n}}", None),
        ("foo = class {bar() {\r\n}}", None),
        ("class Foo {static  {\r\n}}", None),
        ("class Foo {\r\n}", None),
        ("foo = class {\r\n}", None),
        ("with (foo) {     }", None),
        (
            "try {
				foo();
			} catch (error) {
				       
			}",
            None,
        ),
    ];
    let fix = vec![
        ("const a = {\n};", "const a = {};"),
        ("return {\n\n};", "return {};"),
        ("const x = () => {\n\n};", "const x = () => {};"),
        ("class A {\n}", "class A {}"),
        ("function a(){ }", "function a(){}"),
        ("do { }while(true)", "do {}while(true)"),
        ("class A {\nstatic { }\n}", "class A {\nstatic {}\n}"),
        ("class A {\nstatic{ }\n}", "class A {\nstatic {}\n}"),
        ("with (foo) {   }", "with (foo) {}"),
        ("\nif (true) {\n}", "\nif (true) {}"),
        ("\nif (true) {   }", "\nif (true) {}"),
        ("try{  }catch{  }", "try{}catch{}"),
        ("for(let i = 0; i <3; i += 1) {\n  }", "for(let i = 0; i <3; i += 1) {}"),
        ("try{console.log('Hello');}finally{ \n}", "try{console.log('Hello');}finally{}"),
        ("try{\nconsole.log(\'test\');\n}catch{ }\n", "try{\nconsole.log(\'test\');\n}catch{}\n"),
    ];

    Tester::new(EmptyBraceSpaces::NAME, EmptyBraceSpaces::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
