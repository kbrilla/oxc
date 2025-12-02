use oxc_ast::{
    AstKind,
    ast::{Expression, match_member_expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, ast_util::is_method_call, context::LintContext, rule::Rule};

fn no_array_for_each_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not use `Array#forEach`")
        .with_help("Replace it with a for loop. For loop is faster, more readable, and you can use `break` or `return` to exit early.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoArrayForEach;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Forbids the use of `Array#forEach` in favor of a for loop.
    ///
    /// ### Why is this bad?
    ///
    /// Benefits of [`for…of` statement](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/for...of) over the `forEach` method can include:
    ///
    /// - Faster
    /// - Better readability
    /// - Ability to exit early with `break` or `return`
    ///
    /// Additionally, using `for…of` has great benefits if you are using TypeScript, because it does not cause a function boundary to be crossed. This means that type-narrowing earlier on in the current scope will work properly while inside of the loop (without having to re-type-narrow). Furthermore, any mutated variables inside of the loop will picked up on for the purposes of determining if a variable is being used.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const foo = [1, 2, 3];
    /// foo.forEach((element) => { /* ... */ });
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const foo = [1, 2, 3];
    /// for (const element of foo) { /* ... */ }
    /// ```
    NoArrayForEach,
    unicorn,
    restriction,
    pending
);

impl Rule for NoArrayForEach {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };

        let Some(member_expr) = (call_expr).callee.get_member_expr() else {
            return;
        };

        let Some((_span, _)) = member_expr.static_property_info() else {
            return;
        };

        if is_method_call(call_expr, None, Some(&["forEach"]), None, None)
            && !member_expr.is_computed()
        {
            let object = member_expr.object();

            match object {
                Expression::Identifier(ident) => {
                    if IGNORED_OBJECTS.contains(&ident.name.as_str()) {
                        return;
                    }
                }
                match_member_expression!(Expression) => {
                    if let Some(name) = object.to_member_expression().static_property_name()
                        && IGNORED_OBJECTS.contains(&name)
                    {
                        return;
                    }
                }
                _ => {}
            }

            let Some((span, _)) = member_expr.static_property_info() else {
                return;
            };

            ctx.diagnostic(no_array_for_each_diagnostic(span));
        }
    }
}

pub const IGNORED_OBJECTS: [&str; 3] = ["Children", "r", "pIteration"];

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"new foo.forEach(element => bar())", None),
        (r"forEach(element => bar())", None),
        (r"foo.notForEach(element => bar())", None),
        (r"React.Children.forEach(children, (child) => {});", None),
        (r"Children.forEach(children, (child) => {});", None),
    ];

    let fail = vec![
        (r"foo.forEach?.(element => bar(element))", None),
        (r"1?.forEach((a, b) => call(a, b))", None),
        (r"array.forEach((arrayInArray) => arrayInArray.forEach(element => bar(element)));", None),
        (r"array.forEach((arrayInArray) => arrayInArray?.forEach(element => bar(element)));", None),
        (r"array.forEach((element, index = element) => {})", None),
        (r"array.forEach(({foo}, index = foo) => {})", None),
        (r"array.forEach((element, {bar = element}) => {})", None),
        (r"array.forEach(({foo}, {bar = foo}) => {})", None),
        (r"foo.forEach(function(element, element1) {})", None),
        (r"foo.forEach(function element(element, element1) {})", None),
        (r"this._listeners.forEach((listener: () => void) => listener());", None),
        (r"return foo.forEach(element => {bar(element)});", None),
        ("foo.forEach?.(element => bar(element))", None),
        ("((  foo.forEach(element => bar(element))  ))", None),
        ("((  foo?.forEach(element => bar(element))  ))", None),
        ("foo.forEach(element => bar(element), thisArgument)", None),
        ("foo?.forEach(element => bar(element), thisArgument)", None),
        ("foo.forEach()", None),
        ("foo?.forEach()", None),
        ("const baz = foo.forEach(element => bar(element))", None),
        ("const baz = foo?.forEach(element => bar(element))", None),
        ("foo.forEach(bar)", None),
        ("foo?.forEach(bar)", None),
        ("foo.forEach(async function(element) {})", None),
        ("foo?.forEach(async function(element) {})", None),
        ("foo.forEach(function * (element) {})", None),
        ("foo?.forEach(function * (element) {})", None),
        ("foo.forEach(() => bar())", None),
        ("foo?.forEach(() => bar())", None),
        ("foo.forEach((element, index, array) => bar())", None),
        ("foo?.forEach((element, index, array) => bar())", None),
        ("property.forEach(({property}) => bar(property))", None),
        ("property?.forEach(({property}) => bar(property))", None),
        ("() => foo.forEach()", None),
        ("() => foo?.forEach()", None),
        ("foo.forEach((element = {}) => call(element))", None),
        ("foo?.forEach((element = {}) => call(element))", None),
        (
            "foo.forEach(element => {
				do {
					return
				} while (element)
			});",
            None,
        ),
        (
            "foo?.forEach(element => {
				do {
					return
				} while (element)
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				while (element) {
					return;
				}
			});",
            None,
        ),
        (
            "foo?.forEach(element => {
				while (element) {
					return;
				}
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				for (let i = 0; i < 2; i++) {
					return;
				}
			});",
            None,
        ),
        (
            "foo?.forEach(element => {
				for (let i = 0; i < 2; i++) {
					return;
				}
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				for (let i in element) {
					return;
				}
			});",
            None,
        ),
        (
            "foo?.forEach(element => {
				for (let i in element) {
					return;
				}
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				for (let i of element) {
					return;
				}
			});",
            None,
        ),
        (
            "foo?.forEach(element => {
				for (let i of element) {
					return;
				}
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				switch (element) {
					case 1:
						break;
					case 2:
						return;
				}
			});",
            None,
        ),
        (
            "foo?.forEach(element => {
				switch (element) {
					case 1:
						break;
					case 2:
						return;
				}
			});",
            None,
        ),
        ("foo.forEach(foo => bar());", None),
        ("foo?.forEach(foo => bar());", None),
        (
            "const foo = [];
			foo.forEach(foo => bar());",
            None,
        ),
        (
            "const foo = [];
			foo?.forEach(foo => bar());",
            None,
        ),
        (
            "const foo = [];
			function unicorn() {
				foo.forEach(foo => bar());
			}",
            None,
        ),
        (
            "const foo = [];
			function unicorn() {
				foo?.forEach(foo => bar());
			}",
            None,
        ),
        ("index.forEach((a, index) => bar());", None),
        ("index?.forEach((a, index) => bar());", None),
        (
            "const index = [];
			index.forEach((a, index) => bar());",
            None,
        ),
        (
            "const index = [];
			index?.forEach((a, index) => bar());",
            None,
        ),
        (
            "const index = [];
			function unicorn() {
				index.forEach((a, index) => bar());
			}",
            None,
        ),
        (
            "const index = [];
			function unicorn() {
				index?.forEach((a, index) => bar());
			}",
            None,
        ),
        ("a[foo].forEach(foo => bar());", None),
        ("a[foo]?.forEach(foo => bar());", None),
        (
            "const foo = 1;
			a[foo].forEach(foo => bar());",
            None,
        ),
        (
            "const foo = 1;
			a[foo]?.forEach(foo => bar());",
            None,
        ),
        (
            "const foo = 1;
			function unicorn() {
				a[foo].forEach(foo => bar());
			}",
            None,
        ),
        (
            "const foo = 1;
			function unicorn() {
				a[foo]?.forEach(foo => bar());
			}",
            None,
        ),
        ("a[index].forEach((b, index) => bar());", None),
        ("a[index]?.forEach((b, index) => bar());", None),
        ("a((foo) => foo).forEach(foo => bar());", None),
        ("a((foo) => foo)?.forEach(foo => bar());", None),
        ("a((foo, index) => foo + index).forEach((foo, index) => bar());", None),
        ("a((foo, index) => foo + index)?.forEach((foo, index) => bar());", None),
        (
            "const foo = [];
			const index = 1;
			a.forEach((foo, index) => foo[index]);",
            None,
        ),
        (
            "const foo = [];
			const index = 1;
			a?.forEach((foo, index) => foo[index]);",
            None,
        ),
        (
            "foo.forEach(function a(element) {
				bar(a)
			})",
            None,
        ),
        (
            "foo?.forEach(function a(element) {
				bar(a)
			})",
            None,
        ),
        (
            "foo.forEach(function a(element) {
				function b() {
					bar(a)
				}
			})",
            None,
        ),
        (
            "foo?.forEach(function a(element) {
				function b() {
					bar(a)
				}
			})",
            None,
        ),
        (
            "foo.forEach(function a(element) {
				function b(a) {
					bar(a)
				}
			})",
            None,
        ),
        (
            "foo?.forEach(function a(element) {
				function b(a) {
					bar(a)
				}
			})",
            None,
        ),
        (
            "foo.forEach(function(element) {
				bar(this)
			})",
            None,
        ),
        (
            "foo?.forEach(function(element) {
				bar(this)
			})",
            None,
        ),
        (
            "foo.forEach(function(element) {
				function b() {
					bar(this)
				}
			})",
            None,
        ),
        (
            "foo?.forEach(function(element) {
				function b() {
					bar(this)
				}
			})",
            None,
        ),
        (
            "foo.forEach(function(element) {
				const x = b => {
					bar(this)
				}
			})",
            None,
        ),
        (
            "foo?.forEach(function(element) {
				const x = b => {
					bar(this)
				}
			})",
            None,
        ),
        (
            "foo.forEach((element) => {
				bar(this)
			})",
            None,
        ),
        (
            "foo?.forEach((element) => {
				bar(this)
			})",
            None,
        ),
        (
            "foo.forEach(function(element) {
				bar(arguments)
			})",
            None,
        ),
        (
            "foo?.forEach(function(element) {
				bar(arguments)
			})",
            None,
        ),
        (
            "foo.forEach(function(element) {
				function b() {
					bar(arguments)
				}
			})",
            None,
        ),
        (
            "foo?.forEach(function(element) {
				function b() {
					bar(arguments)
				}
			})",
            None,
        ),
        (
            "foo.forEach(function(element) {
				const b = () => {
					bar(arguments)
				}
			})",
            None,
        ),
        (
            "foo?.forEach(function(element) {
				const b = () => {
					bar(arguments)
				}
			})",
            None,
        ),
        (
            "foo.forEach((element) => {
				bar(arguments)
			})",
            None,
        ),
        (
            "foo?.forEach((element) => {
				bar(arguments)
			})",
            None,
        ),
        ("a = foo?.bar.forEach((element) => bar(element));", None),
        ("a = foo?.bar?.forEach((element) => bar(element));", None),
        (
            "foo.forEach(function (element) {
				bar(element);
			});",
            None,
        ),
        (
            "foo?.forEach(function (element) {
				bar(element);
			});",
            None,
        ),
        (
            "foo.forEach(function withName(element) {
				bar(element);
			});",
            None,
        ),
        (
            "foo?.forEach(function withName(element) {
				bar(element);
			});",
            None,
        ),
        (
            "foo.forEach((element) => {
				bar(element);
			});",
            None,
        ),
        (
            "foo?.forEach((element) => {
				bar(element);
			});",
            None,
        ),
        ("foo.forEach((element) => bar(element));", None),
        ("foo?.forEach((element) => bar(element));", None),
        (
            "foo.forEach(function (element, index) {
				bar(element, index);
			});",
            None,
        ),
        (
            "foo?.forEach(function (element, index) {
				bar(element, index);
			});",
            None,
        ),
        (
            "foo.forEach(function withName(element, index) {
				bar(element, index);
			});",
            None,
        ),
        (
            "foo?.forEach(function withName(element, index) {
				bar(element, index);
			});",
            None,
        ),
        (
            "foo.forEach((element, index) => {
				bar(element, index);
			});",
            None,
        ),
        (
            "foo?.forEach((element, index) => {
				bar(element, index);
			});",
            None,
        ),
        ("foo.forEach((element, index) => bar(element, index));", None),
        ("foo?.forEach((element, index) => bar(element, index));", None),
        ("foo?.bar.forEach((element) => bar(element));", None),
        ("foo?.bar?.forEach((element) => bar(element));", None),
        ("foo.bar.forEach((element) => log(element))", None),
        ("foo.bar?.forEach((element) => log(element))", None),
        ("foo.bar().forEach((element) => log(element))", None),
        ("foo.bar()?.forEach((element) => log(element))", None),
        ("(a ? b : c).forEach((element) => log(element))", None),
        ("(a ? b : c)?.forEach((element) => log(element))", None),
        ("(a ? b : c()).forEach((element) => log(element))", None),
        ("(a ? b : c())?.forEach((element) => log(element))", None),
        ("(foo || bar).forEach((element) => log(element))", None),
        ("(foo || bar)?.forEach((element) => log(element))", None),
        ("(foo || bar()).forEach((element) => log(element))", None),
        ("(foo || bar())?.forEach((element) => log(element))", None),
        ("(foo).forEach((element, index) => bar(element, index))", None),
        ("(foo)?.forEach((element, index) => bar(element, index))", None),
        ("(0, foo).forEach((element, index) => bar(element, index))", None),
        ("(0, foo)?.forEach((element, index) => bar(element, index))", None),
        (
            "foo.forEach(function (element) {
				bar(element);
			},);",
            None,
        ),
        (
            "foo?.forEach(function (element) {
				bar(element);
			},);",
            None,
        ),
        (
            "foo.forEach(function withName(element) {
				bar(element);
			},);",
            None,
        ),
        (
            "foo?.forEach(function withName(element) {
				bar(element);
			},);",
            None,
        ),
        (
            "foo.forEach((element) => {
				bar(element);
			},);",
            None,
        ),
        (
            "foo?.forEach((element) => {
				bar(element);
			},);",
            None,
        ),
        ("foo.forEach((element) => bar(element),);", None),
        ("foo?.forEach((element) => bar(element),);", None),
        (
            "foo.forEach((element) => bar(element))
			;[foo].pop();",
            None,
        ),
        (
            "foo?.forEach((element) => bar(element))
			;[foo].pop();",
            None,
        ),
        (
            "foo.forEach((element) => {
				bar(element);
			});
			function noneRelatedFunction() {
				while (element) {
					return;
				}
			}",
            None,
        ),
        (
            "foo?.forEach((element) => {
				bar(element);
			});
			function noneRelatedFunction() {
				while (element) {
					return;
				}
			}",
            None,
        ),
        ("foo.forEach(element => ({}))", None),
        ("foo?.forEach(element => ({}))", None),
        ("foo.forEach((((((element => bar(element)))))));", None),
        ("foo?.forEach((((((element => bar(element)))))));", None),
        (
            "foo.forEach((element) => {
				if (1) {
					return;
				}
				if (1) {
					return
				}
				if (1) {
					return!true;
			10 | 	}
			11 | 	if (1) {
			12 | 		return!true
			13 | 	}
			14 | 	if (1) {
			15 | 		return bar();
			16 | 	}
			17 | 	if (1) {
			18 | 		return bar()
			19 | 		unreachable();
			20 | 	}
			21 | 	if (1) {
			22 | 		return {};
			23 | 	}
			24 | 	if (1) {
			25 | 		return ({});
			26 | 	}
			27 | 	if (1) {
			28 | 		return {a} = a;
			29 | 	}
			30 | 	if (1) {
			31 | 		return [a] = a;
			32 | 	}
			33 | 	if (1) {
			34 | 		foo
			35 | 		return []
			36 | 	}
			37 | 	if (1) {
			38 | 		foo
			39 | 		return [foo] = bar;
			40 | 	}
			41 | });",
            None,
        ),
        (
            "foo?.forEach((element) => {
				if (1) {
					return;
				}
				if (1) {
					return
				}
				if (1) {
					return!true;
			10 | 	}
			11 | 	if (1) {
			12 | 		return!true
			13 | 	}
			14 | 	if (1) {
			15 | 		return bar();
			16 | 	}
			17 | 	if (1) {
			18 | 		return bar()
			19 | 		unreachable();
			20 | 	}
			21 | 	if (1) {
			22 | 		return {};
			23 | 	}
			24 | 	if (1) {
			25 | 		return ({});
			26 | 	}
			27 | 	if (1) {
			28 | 		return {a} = a;
			29 | 	}
			30 | 	if (1) {
			31 | 		return [a] = a;
			32 | 	}
			33 | 	if (1) {
			34 | 		foo
			35 | 		return []
			36 | 	}
			37 | 	if (1) {
			38 | 		foo
			39 | 		return [foo] = bar;
			40 | 	}
			41 | });",
            None,
        ),
        ("node.children.index.forEach((children, index) => process(children, index))", None),
        ("node.children.index?.forEach((children, index) => process(children, index))", None),
        ("(node?.children?.index).forEach((children, index) => process(children, index))", None),
        ("(node?.children?.index)?.forEach((children, index) => process(children, index))", None),
        ("node[children].index.forEach((children, index) => process(children, index))", None),
        ("node[children].index?.forEach((children, index) => process(children, index))", None),
        ("(node.children?.[index]).forEach((children, index) => process(children, index))", None),
        ("(node.children?.[index])?.forEach((children, index) => process(children, index))", None),
        ("[{children: 1, index: 1}].forEach((children, index) => process(children, index))", None),
        ("[{children: 1, index: 1}]?.forEach((children, index) => process(children, index))", None),
        (
            "[{[children]: 1, index: 1}].forEach((children, index) => process(children, index))",
            None,
        ),
        (
            "[{[children]: 1, index: 1}]?.forEach((children, index) => process(children, index))",
            None,
        ),
        (
            "[{[children]: 1, [index]: 1}].forEach((children, index) => process(children, index))",
            None,
        ),
        (
            "[{[children]: 1, [index]: 1}]?.forEach((children, index) => process(children, index))",
            None,
        ),
        ("[{children, index: 1}].forEach((children, index) => process(children, index))", None),
        ("[{children, index: 1}]?.forEach((children, index) => process(children, index))", None),
        ("[{children: 1, index}].forEach((children, index) => process(children, index))", None),
        ("[{children: 1, index}]?.forEach((children, index) => process(children, index))", None),
        ("[function name() {}].forEach((name, index) => process(name, index))", None),
        ("[function name() {}]?.forEach((name, index) => process(name, index))", None),
        (
            "[
				function () {
					function index() {}
				}
			].forEach((name, index) => process(name, index))",
            None,
        ),
        (
            "[
				function () {
					function index() {}
				}
			]?.forEach((name, index) => process(name, index))",
            None,
        ),
        (
            "[
				function () {
					class index {}
				}
			].forEach((name, index) => process(name, index))",
            None,
        ),
        (
            "[
				function () {
					class index {}
				}
			]?.forEach((name, index) => process(name, index))",
            None,
        ),
        ("[class Foo{}].forEach((Foo, index) => process(Foo, index))", None),
        ("[class Foo{}]?.forEach((Foo, index) => process(Foo, index))", None),
        ("[class Foo{}].forEach((X, Foo) => process(X, Foo))", None),
        ("[class Foo{}]?.forEach((X, Foo) => process(X, Foo))", None),
        (
            "[
				class Foo {
					bar() {}
				}
			].forEach((Foo, bar) => process(Foo, bar))",
            None,
        ),
        (
            "[
				class Foo {
					bar() {}
				}
			]?.forEach((Foo, bar) => process(Foo, bar))",
            None,
        ),
        ("foo.React.Children.forEach(bar)", None),
        ("foo.React.Children?.forEach(bar)", None),
        ("NotReact.Children.forEach(bar)", None),
        ("NotReact.Children?.forEach(bar)", None),
        ("React.NotChildren.forEach(bar)", None),
        ("React.NotChildren?.forEach(bar)", None),
        ("React?.Children.forEach(bar)", None),
        ("React?.Children?.forEach(bar)", None),
        ("NotChildren.forEach(bar)", None),
        ("NotChildren?.forEach(bar)", None),
        (
            "foo.forEach(element => {
				element ++;
			})",
            None,
        ),
        (
            "foo?.forEach(element => {
				element ++;
			})",
            None,
        ),
        (
            "foo.forEach(element => {
				const a = -- element;
			})",
            None,
        ),
        (
            "foo?.forEach(element => {
				const a = -- element;
			})",
            None,
        ),
        (
            "foo.forEach((element, index) => {
				index ++;
				element = 2
			});",
            None,
        ),
        (
            "foo?.forEach((element, index) => {
				index ++;
				element = 2
			});",
            None,
        ),
        (
            "foo.forEach((element, index) => {
				element >>>= 2;
			});",
            None,
        ),
        (
            "foo?.forEach((element, index) => {
				element >>>= 2;
			});",
            None,
        ),
        (
            "foo.forEach((element, index) => {
				const a = element = 1;
			});",
            None,
        ),
        (
            "foo?.forEach((element, index) => {
				const a = element = 1;
			});",
            None,
        ),
        (
            "foo.forEach((element, index) => {
				let a;
				a >>>= element;
			});",
            None,
        ),
        (
            "foo?.forEach((element, index) => {
				let a;
				a >>>= element;
			});",
            None,
        ),
        ("foo.forEach(({property}) => {bar(property)})", None),
        ("foo?.forEach(({property}) => {bar(property)})", None),
        ("foo.forEach(({foo: {foo: [property]}}) => {bar(property, index)})", None),
        ("foo?.forEach(({foo: {foo: [property]}}) => {bar(property, index)})", None),
        ("foo.forEach((element, {bar: {bar: [index]}}) => {bar(element, index)})", None),
        ("foo?.forEach((element, {bar: {bar: [index]}}) => {bar(element, index)})", None),
        ("foo.forEach((element = elementDefaultValue, index = indexDefaultValue) => {})", None),
        ("foo?.forEach((element = elementDefaultValue, index = indexDefaultValue) => {})", None),
        ("foo.forEach(({}) => {})", None),
        ("foo?.forEach(({}) => {})", None),
        ("foo.forEach(function foo({a, b, c, d}) {})", None),
        ("foo?.forEach(function foo({a, b, c, d}) {})", None),
        ("foo.forEach(function foo({a, b, c, d, foo}) {})", None),
        ("foo?.forEach(function foo({a, b, c, d, foo}) {})", None),
        ("foo.forEach(({foo: property}) => {bar(property)})", None),
        ("foo?.forEach(({foo: property}) => {bar(property)})", None),
        ("foo.forEach(({[foo]: property}) => {bar(property)})", None),
        ("foo?.forEach(({[foo]: property}) => {bar(property)})", None),
        (
            "foo.forEach(({element}, index) => {
				element &&= 2;
			});",
            None,
        ),
        (
            "foo?.forEach(({element}, index) => {
				element &&= 2;
			});",
            None,
        ),
        (
            "foo.forEach(_ => {
				if (true) return {};
			})",
            None,
        ),
        (
            "foo?.forEach(_ => {
				if (true) return {};
			})",
            None,
        ),
        (
            "foo.forEach(_ => {
				if (true);
				else return {};
			})",
            None,
        ),
        (
            "foo?.forEach(_ => {
				if (true);
				else return {};
			})",
            None,
        ),
        ("if (true) {} else[foo].forEach((element) => {})", None),
        ("if (true) {} else[foo]?.forEach((element) => {})", None),
        ("const a = () => ((  foo.forEach(element => bar(element))  ))", None),
        ("const a = () => ((  foo?.forEach(element => bar(element))  ))", None),
        ("const a = () => ((  foo.forEach(element => bar(element))  ));", None),
        ("const a = () => ((  foo?.forEach(element => bar(element))  ));", None),
        ("const a = () => foo.forEach(element => bar(element))", None),
        ("const a = () => foo?.forEach(element => bar(element))", None),
        ("const a = () => foo.forEach(element => bar(element));", None),
        ("const a = () => foo?.forEach(element => bar(element));", None),
        ("const a = () => void foo.forEach(element => bar(element));", None),
        ("const a = () => void foo?.forEach(element => bar(element));", None),
        ("1?.forEach((a, b) => call(a, b))", None),
        ("array.forEach((arrayInArray) => arrayInArray.forEach(element => bar(element)));", None),
        ("array.forEach((arrayInArray) => arrayInArray?.forEach(element => bar(element)));", None),
        (
            "foo.forEach(element => {
				({element} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({element: a} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({a: element} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({[element]: a} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({[a]: element} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({element = a} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({a = element} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[element] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[element = a] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[a = element] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {element}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {element: a}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {a: element}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {[element]: a}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {[a]: element}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {element = a}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: {a = element}} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: [element]} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: [element = a]} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				({deep: [a = element]} = bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{element}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{element: a}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{a: element}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{[element]: a}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{[a]: element}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{element = a}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[{a = element}] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[[element]] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[[element = a]] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[[a = element]] = bar;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[
					bar = ((element) => {
						[element] = array;
					})(element)
				] = baz;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[
					bar = ((element = array) => element)(element)
				] = baz;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				[
					bar = (([element] = array) => element)(element)
				] = baz;
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				for (element in bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				for ([{element}] of bar);
			});",
            None,
        ),
        (
            "foo.forEach(element => {
				for (key in element);
				for (item of element);
			});",
            None,
        ),
        (
            "foo.forEach((element, index) => {
				for (index of bar);
			});",
            None,
        ),
        ("array.forEach((element, index = element) => {})", None),
        ("array.forEach(({foo}, index = foo) => {})", None),
        ("array.forEach((element, {bar = element}) => {})", None),
        ("array.forEach(({foo}, {bar = foo}) => {})", None),
    ];

    Tester::new(NoArrayForEach::NAME, NoArrayForEach::PLUGIN, pass, fail).test_and_snapshot();
}
