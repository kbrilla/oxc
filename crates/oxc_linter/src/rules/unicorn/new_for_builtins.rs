use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::operator::BinaryOperator;

use crate::{AstNode, context::LintContext, globals::GLOBAL_OBJECT_NAMES, rule::Rule};

fn enforce(span: Span, fn_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Use `new {fn_name}()` instead of `{fn_name}()`")).with_label(span)
}

fn disallow(span: Span, fn_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Use `{fn_name}()` instead of `new {fn_name}()`")).with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NewForBuiltins;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces the use of `new` for the following builtins: `Object`, `Array`, `ArrayBuffer`, `BigInt64Array`,
    /// `BigUint64Array`, `DataView`, `Date`, `Error`, `Float32Array`, `Float64Array`, `Function`, `Int8Array`,
    /// `Int16Array`, `Int32Array`, `Map`, `WeakMap`, `Set`, `WeakSet`, `Promise`, `RegExp`, `Uint8Array`,
    /// `Uint16Array`, `Uint32Array`, `Uint8ClampedArray`, `SharedArrayBuffer`, `Proxy`, `WeakRef`, `FinalizationRegistry`.
    ///
    /// Disallows the use of `new` for the following builtins: `String`, `Number`, `Boolean`, `Symbol`, `BigInt`.
    ///
    /// ### Why is this bad?
    ///
    /// Using `new` inconsistently can cause confusion. Constructors like `Array` and `RegExp` should always use `new`
    /// to ensure the expected instance type. Meanwhile, `String`, `Number`, `Boolean`, `Symbol`, and `BigInt` should not use `new`,
    /// as they create object wrappers instead of primitive values.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const foo = new String('hello world');
    /// const bar = Array(1, 2, 3);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const foo = String('hello world');
    /// const bar = new Array(1, 2, 3);
    /// ```
    NewForBuiltins,
    unicorn,
    pedantic
);

impl Rule for NewForBuiltins {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::NewExpression(new_expr) => {
                let Some(builtin_name) = is_expr_global_builtin(&new_expr.callee, ctx) else {
                    return;
                };

                if DISALLOW_NEW_FOR_BUILTINS.contains(&builtin_name) {
                    ctx.diagnostic(disallow(new_expr.span, builtin_name));
                }
            }
            AstKind::CallExpression(call_expr) => {
                let Some(builtin_name) = is_expr_global_builtin(&call_expr.callee, ctx) else {
                    return;
                };

                if ENFORCE_NEW_FOR_BUILTINS.contains(builtin_name) {
                    if builtin_name == "Object" {
                        let parent_kind = ctx.nodes().parent_kind(node.id());
                        if let AstKind::BinaryExpression(bin_expr) = parent_kind
                            && (bin_expr.operator == BinaryOperator::StrictEquality
                                || bin_expr.operator == BinaryOperator::StrictInequality)
                        {
                            return;
                        }
                    }

                    ctx.diagnostic(enforce(call_expr.span, builtin_name));
                }
            }
            _ => {}
        }
    }
}

fn is_expr_global_builtin<'a, 'b>(
    expr: &'b Expression<'a>,
    ctx: &'b LintContext<'a>,
) -> Option<&'b str> {
    let expr = expr.without_parentheses();
    if let Expression::Identifier(ident) = expr {
        let name = ident.name.as_str();
        if !ctx.scoping().root_unresolved_references().contains_key(name) {
            return None;
        }

        Some(name)
    } else {
        let member_expr = expr.as_member_expression()?;

        let Expression::Identifier(ident) = member_expr.object() else {
            return None;
        };

        if !GLOBAL_OBJECT_NAMES.contains(&ident.name.as_str()) {
            return None;
        }

        member_expr.static_property_name()
    }
}

const ENFORCE_NEW_FOR_BUILTINS: phf::Set<&'static str> = phf::phf_set![
    "Array",
    "ArrayBuffer",
    "BigInt64Array",
    "BigUint64Array",
    "DataView",
    "Date",
    "Error",
    "FinalizationRegistry",
    "Float32Array",
    "Float64Array",
    "Function",
    "Int16Array",
    "Int32Array",
    "Int8Array",
    "Map",
    "Object",
    "Promise",
    "Proxy",
    "RegExp",
    "Set",
    "SharedArrayBuffer",
    "Uint16Array",
    "Uint32Array",
    "Uint8Array",
    "Uint8ClampedArray",
    "WeakMap",
    "WeakRef",
    "WeakSet",
];

const DISALLOW_NEW_FOR_BUILTINS: [&str; 5] = ["BigInt", "Boolean", "Number", "Symbol", "String"];

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"const foo = new Object()", None),
        (r"const foo = new Array()", None),
        (r"const foo = new ArrayBuffer()", None),
        (r"const foo = new BigInt64Array()", None),
        (r"const foo = new BigUint64Array()", None),
        (r"const foo = new DataView()", None),
        (r"const foo = new Date()", None),
        (r"const foo = new Error()", None),
        (r"const foo = new Float32Array()", None),
        (r"const foo = new Float64Array()", None),
        (r"const foo = new Function()", None),
        (r"const foo = new Int8Array()", None),
        (r"const foo = new Int16Array()", None),
        (r"const foo = new Int32Array()", None),
        (r"const foo = new Map()", None),
        (r"const foo = new Map([['foo', 'bar'], ['unicorn', 'rainbow']])", None),
        (r"const foo = new WeakMap()", None),
        (r"const foo = new Set()", None),
        (r"const foo = new WeakSet()", None),
        (r"const foo = new Promise()", None),
        (r"const foo = new RegExp()", None),
        (r"const foo = new UInt8Array()", None),
        (r"const foo = new UInt16Array()", None),
        (r"const foo = new UInt32Array()", None),
        (r"const foo = new Uint8ClampedArray()", None),
        (r"const foo = BigInt()", None),
        (r"const foo = Boolean()", None),
        (r"const foo = Number()", None),
        (r"const foo = String()", None),
        (r"const foo = Symbol()", None),
        (
            r"
            import { Map } from 'immutable';
            const m = Map();
        ",
            None,
        ),
        (
            r"
        	const {Map} = require('immutable');
        	const foo = Map();
        ",
            None,
        ),
        (
            r"
        	const {String} = require('guitar');
        	const lowE = new String();
        ",
            None,
        ),
        (
            r"
        	import {String} from 'guitar';
        	const lowE = new String();
        ",
            None,
        ),
        (r"new Foo();Bar();", None),
        (r"Foo();new Bar();", None),
        (r"const isObject = v => Object(v) === v;", None),
        (r"const isObject = v => globalThis.Object(v) === v;", None),
        (r"(x) !== Object(x)", None),
    ];

    let fail = vec![
        (r"const object = (Object)();", None),
        (r#"const symbol = new (Symbol)("");"#, None),
        (r#"const symbol = new /* comment */ Symbol("");"#, None),
        (r"const symbol = new Symbol;", None),
        (r"new globalThis.String()", None),
        (r"new global.String()", None),
        (r"new self.String()", None),
        (r"new window.String()", None),
        (r"globalThis.Array()", None),
        (r"global.Array()", None),
        (r"self.Array()", None),
        (r"window.Array()", None),
        (r"globalThis.Array()", None),
        (r"const foo = Object()", None),
        (r"const foo = Array()", None),
        (r"const foo = ArrayBuffer()", None),
        (r"const foo = BigInt64Array()", None),
        (r"const foo = BigUint64Array()", None),
        (r"const foo = DataView()", None),
        (r"const foo = Date()", None),
        (r"const foo = Error()", None),
        (r"const foo = Error('Foo bar')", None),
        (r"const foo = Float32Array()", None),
        (r"const foo = Float64Array()", None),
        (r"const foo = Function()", None),
        (r"const foo = Int8Array()", None),
        (r"const foo = Int16Array()", None),
        (r"const foo = Int32Array()", None),
        (r"const foo = (( Map ))()", None),
        (r"const foo = Map([['foo', 'bar'], ['unicorn', 'rainbow']])", None),
        (r"const foo = WeakMap()", None),
        (r"const foo = Set()", None),
        (r"const foo = WeakSet()", None),
        (r"const foo = Promise()", None),
        (r"const foo = RegExp()", None),
        (r"const foo = Uint8Array()", None),
        (r"const foo = Uint16Array()", None),
        (r"const foo = Uint32Array()", None),
        (r"const foo = Uint8ClampedArray()", None),
        (r"const foo = new BigInt(123)", None),
        (r"const foo = new Boolean()", None),
        (r"const foo = new Number()", None),
        (r"const foo = new Number('123')", None),
        (r"const foo = new String()", None),
        (r"const foo = new Symbol()", None),
        (
            r"
			function varCheck() {
				{
					var WeakMap = function() {};
				}
				// This should not reported
				return WeakMap()
			}
			function constCheck() {
				{
					const Array = function() {};
				}
				return Array()
			}
			function letCheck() {
				{
					let Map = function() {};
				}
				return Map()
			}
        ",
            None,
        ),
        ("const object = (Object)();", None),
        ("const symbol = new Symbol;", None),
        (
            "() => {
				return new // 1
					Symbol();
			}",
            None,
        ),
        (
            "() => {
				return (
					new // 2
						Symbol()
				);
			}",
            None,
        ),
        (
            "() => {
				return new // 3
					(Symbol);
			}",
            None,
        ),
        (
            "() => {
				return new // 4
					Symbol;
			}",
            None,
        ),
        (
            "() => {
				return (
					new // 5
						Symbol
				);
			}",
            None,
        ),
        (
            "() => {
				return (
					new // 6
						(Symbol)
				);
			}",
            None,
        ),
        (
            "() => {
				throw new // 1
					Symbol();
			}",
            None,
        ),
        (
            "() => {
				return new /**/ Symbol;
			}",
            None,
        ),
        ("new globalThis.String()", None),
        ("new global.String()", None),
        ("new self.String()", None),
        ("new window.String()", None),
        (
            "const {String} = globalThis;
			new String();",
            None,
        ),
        (
            "const {String: RenamedString} = globalThis;
			new RenamedString();",
            None,
        ),
        (
            "const RenamedString = globalThis.String;
			new RenamedString();",
            None,
        ),
        ("globalThis.Array()", None),
        ("global.Array()", None),
        ("self.Array()", None),
        ("window.Array()", None),
        (
            "const {Array: RenamedArray} = globalThis;
			RenamedArray();",
            None,
        ),
        ("globalThis.Array()", None),
        (
            "const {Array} = globalThis;
			Array();",
            None,
        ),
        ("const foo = Object()", None),
        ("const foo = Array()", None),
        ("const foo = ArrayBuffer()", None),
        ("const foo = BigInt64Array()", None),
        ("const foo = BigUint64Array()", None),
        ("const foo = DataView()", None),
        ("const foo = Error()", None),
        ("const foo = Error('Foo bar')", None),
        ("const foo = Float16Array()", None),
        ("const foo = Float32Array()", None),
        ("const foo = Float64Array()", None),
        ("const foo = Function()", None),
        ("const foo = Int8Array()", None),
        ("const foo = Int16Array()", None),
        ("const foo = Int32Array()", None),
        ("const foo = (( Map ))()", None),
        ("const foo = Map([['foo', 'bar'], ['unicorn', 'rainbow']])", None),
        ("const foo = WeakMap()", None),
        ("const foo = Set()", None),
        ("const foo = WeakSet()", None),
        ("const foo = Promise()", None),
        ("const foo = RegExp()", None),
        ("const foo = Uint8Array()", None),
        ("const foo = Uint16Array()", None),
        ("const foo = Uint32Array()", None),
        ("const foo = Uint8ClampedArray()", None),
        ("const foo = new BigInt(123)", None),
        ("const foo = new Boolean()", None),
        ("const foo = new Number()", None),
        ("const foo = new Number('123')", None),
        ("const foo = new String()", None),
        ("const foo = new Symbol()", None),
        (
            "function varCheck() {
				{
					var WeakMap = function() {};
				}
				// This should not reported
				return WeakMap()
			}
			function constCheck() {
				{
			10 | 		const Array = function() {};
			11 | 	}
			12 | 	return Array()
			13 | }
			14 | function letCheck() {
			15 | 	{
			16 | 		let Map = function() {};
			17 | 	}
			18 | 	return Map()
			19 | }",
            None,
        ),
        (
            "function foo() {
				return(globalThis).Map()
			}",
            None,
        ),
        ("const foo = Date();", None),
        ("const foo = globalThis.Date();", None),
        (
            "function foo() {
				return(globalThis).Date();
			}",
            None,
        ),
        ("const foo = Date(/*comment*/);", None),
        ("const foo = globalThis/*comment*/.Date();", None),
        ("const foo = Date(bar);", None),
    ];

    Tester::new(NewForBuiltins::NAME, NewForBuiltins::PLUGIN, pass, fail).test_and_snapshot();
}
