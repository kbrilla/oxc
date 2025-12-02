use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::Rule,
};

fn prefer_switch_diagnostic(span: Span) -> OxcDiagnostic {
    // See <https://oxc.rs/docs/contribute/linter/adding-rules.html#diagnostics> for details
    OxcDiagnostic::warn("Should be an imperative statement about what is wrong")
        .with_help("Should be a command-like statement that tells the user how to fix the issue")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferSwitch;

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
    PreferSwitch,
    unicorn,
    nursery, // TODO: change category to `correctness`, `suspicious`, `pedantic`, `perf`, `restriction`, or `style`
             // See <https://oxc.rs/docs/contribute/linter.html#rule-category> for details
    pending, // TODO: describe fix capabilities. Remove if no fix can be done,
             // keep at 'pending' if you think one could be added but don't know how.
             // Options are 'fix', 'fix_dangerous', 'suggestion', and 'conditional_fix_suggestion'
);

impl Rule for PreferSwitch {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {}
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![];

    let fail = vec![
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else {
				// default
			}",
            None,
            None,
        ),
        (
            "if (foo === 1) (notBlock())
			else if (foo === 2) (notBlock())
			else if (foo === 3) (notBlock())
			else (notBlock())",
            None,
            None,
        ),
        (
            "if (bar = 1) {}
			else if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else if (bar === 3) {}",
            None,
            None,
        ),
        (
            "if (foo === 0) {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "if (1 === foo) {}
			else if (foo === 2) {}
			else if (3 === foo) {}",
            None,
            None,
        ),
        (
            "if (true === foo) {}
			else if (bar.bar === true) {}
			else if (true === baz()) {}",
            None,
            None,
        ),
        (
            "if (foo === ((0, 1))) {}
			else if (foo === (bar + 2)) {}
			else if (foo === (baz = 2)) {}",
            None,
            None,
        ),
        (
            r#"// Should use "foo" as discriminant
			if (foo === bar) {}
			else if (foo === bar) {}
			else if (foo === bar) {}
			5 |
			// Should use "bar" as discriminant
			if (bar === foo) {}
			else if (bar === foo) {}
			else if (foo === bar) {}"#,
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else if (foo === 4) {}
			else if (foo === 5) {}
			else if (foo === 6) {}
			else if (foo === 7) {}
			else if (foo === 8) {}
			else if (foo === 9) {}
			10 | else if (foo === 10) {}
			11 | else if (foo === 11) {}
			12 | else if (foo === 12) {}
			13 | else if (foo === 13) {}
			14 | else if (foo === 14) {}
			15 | else if (foo === 15) {}
			16 | else if (foo === 16) {}
			17 | else if (foo === 17) {}
			18 | else if (foo === 18) {}
			19 | else if (foo === 19) {}
			20 | else if (foo === 20) {}
			21 | else if (foo === 21) {}
			22 | else if (foo === 22) {}
			23 | else if (foo === 23) {}
			24 | else if (foo === 24) {}
			25 | else if (foo === 25) {}
			26 | else if (foo === 26) {}
			27 | else if (foo === 27) {}
			28 | else if (foo === 28) {}
			29 | else if (foo === 29) {}
			30 | else if (foo === 30) {}
			31 | else if (foo === 31) {}
			32 | else if (foo === 32) {}
			33 | else if (foo === 33) {}
			34 | else if (foo === 34) {}
			35 | else if (foo === 35) {}
			36 | else if (foo === 36) {}
			37 | else if (foo === 37) {}
			38 | else if (foo === 38) {}
			39 | else if (foo === 39) {}
			40 | else if (foo === 40) {}
			41 | else if (foo === 41) {}
			42 | else if (foo === 42) {}
			43 | else if (foo === 43) {}
			44 | else if (foo === 44) {}
			45 | else if (foo === 45) {}
			46 | else if (foo === 46) {}
			47 | else if (foo === 47) {}
			48 | else if (foo === 48) {}
			49 | else if (foo === 49) {}
			50 | else if (foo === 50) {}
			51 | else {}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if ((foo === 2 || foo === 3) || (foo === 4)) {}
			else if (foo === 5) {}",
            None,
            None,
        ),
        (
            "function foo() {
				for (const a of b) {
					if (foo === 1) {
						return 1;
					} else if (foo === 2) {
						throw new Error();
					} else if (foo === 3) {
						alert(foo);
					} else {
			10 | 			console.log('wow');
			11 | 		}
			12 | 	}
			13 | }",
            None,
            None,
        ),
        (
            "function foo() {
				return bar.map(foo => {
					if (foo === 1) return foo;
					else if (foo === 2) throw new Error();
					else if (foo === 3) foo++
					else console.log('wow');
				})
			}",
            None,
            None,
        ),
        (
            "if (one) {}
			else if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else if (two) {}
			else if (bar === 1) {}
			else if (bar === 2) {}
			else if (bar === 3) {}
			else if (foo === 1) {}
			10 | else if (foo === 2) {}
			11 | else if (foo === 3) {}",
            None,
            None,
        ),
        (
            r#"if (foo.baz === 1) {}
			else if (foo['baz'] === 2) {}
			else if (foo["ba" + 'z'] === 3) {}"#,
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
					for (const foo of bar) {
						break;
					}
				} else if (foo === 2) {
				} else if (foo === 3) {
				}
			}",
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
					break;
				} else if (foo === 2) {
				} else if (foo === 3) {
				}
			}",
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
				} else if (foo === 2) {
					break;
				} else if (foo === 3) {
				}
			}",
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
				} else if (foo === 2) {
				} else if (foo === 3) {
					if (a) {
						if (b) {
							if (c) {
								break;
							}
			10 | 			}
			11 | 		}
			12 | 	}
			13 | }",
            None,
            None,
        ),
        (
            "switch (bar) {
				case 'bar':
					if (foo === 1) {
					} else if (foo === 2) {
					} else if (foo === 3) {
						break;
					}
			}",
            None,
            None,
        ),
        (
            r#"function unicorn() {
				if (foo === 1) return 1;
				else if (foo === 2) throw new Error("");
				else if (foo === 3) process.exit(1);
				else if (foo === 4) {}
				else if (foo === 5) ;
				else if (foo === 6) {
					return 6;
					// Already unreachable
			10 | 		call();
			11 | 	}
			12 | 	else if (foo === 7) {
			13 | 		return 7;
			14 | 		// EmptyStatement after return
			15 | 		;;;;;;
			16 | 	}
			17 | 	else if (foo === 8) {
			18 | 		return 8;
			19 | 		// FunctionDeclaration after return
			20 | 		function afterReturn() {}
			21 | 	}
			22 | 	else if (foo === 9) {
			23 | 		return 9;
			24 | 		// FunctionExpression after return
			25 | 		const afterReturn = function afterReturn() {return 9}
			26 | 	}
			27 | 	else if (foo === 10) {
			28 | 		{{{
			29 | 			return 10;
			30 | 		};};};
			31 | 	}
			32 | 	else if (foo === 11) {
			33 | 		return 11;
			34 |
			35 | 		{{{
			36 | 			;;;
			37 | 			function afterReturn() {}
			38 | 			;;;
			39 | 			function afterReturn2() {}
			40 | 			;;;
			41 | 		}}}
			42 | 	}
			43 | 	else if (foo === 12) {
			44 | 		return twelve;
			45 | 		var twelve = 12;
			46 | 	}
			47 | 	else return 'default';
			48 | }"#,
            None,
            None,
        ),
        (
            "function unicorn() {
				if (foo === 1) {
					if (true) {
						throw error;
					} else {
						return false;
					}
				}
				else if (foo === 2) {
			10 | 		if (true) {
			11 | 			throw error;
			12 | 		}
			13 | 	// no else, need break
			14 | 	}
			15 | 	else if (foo === 3) {
			16 | 		if (a) {
			17 | 			return a;
			18 | 		} else if (b) {
			19 | 			return b;
			20 | 		} else if (c) {
			21 | 			return c;
			22 | 		} else if (d) {
			23 | 			if (dd) {
			24 | 				return dd;
			25 | 			} else {
			26 | 				return dd;
			27 | 			}
			28 | 		} else {
			29 | 			return f;
			30 | 		}
			31 | 	}
			32 | 	else if (foo === 4) {
			33 | 		if (a) {
			34 | 			return a;
			35 | 		} else if (b) {
			36 | 			return b;
			37 | 		} else if (c) {
			38 | 			return c;
			39 | 		} else if (d) {
			40 | 			return e;
			41 | 		} // here
			42 | 	// missing else deep inside, need break
			43 | 	}
			44 | 	else if (foo === 5) {
			45 | 		if (a) {
			46 | 			return a;
			47 | 		} else if (b) {
			48 | 			return b;
			49 | 		} else if (c) {
			50 | 			return c;
			51 | 		} else if (d) {
			52 | 			if (dd) {
			53 | 				return dd;
			54 | 			} else if (de) {
			55 | 				return de;
			56 | 			} // here
			57 | 		} else {
			58 | 			return f;
			59 | 		}
			60 | 	// missing else deep inside, need break
			61 | 	}
			62 | 	else if (foo === 6) {
			63 | 		if (a) {
			64 | 			return a;
			65 | 		} else if (b) {
			66 | 			return b;
			67 | 		} else if (c) {
			68 | 			// here
			69 | 		} else if (d) {
			70 | 			return e;
			71 | 		} else {
			72 | 			return f;
			73 | 		}
			74 | 	// missing one return, need break
			75 | 	}
			76 | 	else if (foo === 7) {
			77 | 		if (a) return a;
			78 | 		else if (b) {
			79 | 			return b;;;;;
			80 | 		} else if (c) {
			81 | 			return c;
			82 | 			function x() {}
			83 | 		} else if (d) {
			84 | 			return e;
			85 | 		} else {
			86 | 			return f;
			87 | 		}
			88 | 	}
			89 | }",
            None,
            None,
        ),
        (
            "Options:
			- minimumCases: 2
			Code:
			if (foo === 1) {}
			else if (foo === 2) {}",
            None,
            None,
        ),
        (
            "Options:
			- minimumCases: 2
			Code:
			if (foo === 1) {}
			else if (foo === 2) {}
			else {}",
            None,
            None,
        ),
        (
            "Options:
			- emptyDefaultCase: 'no-default-comment'
			Code:
			function foo() {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "Options:
			- emptyDefaultCase: 'do-nothing-comment'
			Code:
			function foo() {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "Options:
			- emptyDefaultCase: 'no-default-case'
			Code:
			function foo() {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else {
				// default
			}",
            None,
            None,
        ),
        (
            "if (foo === 1) (notBlock())
			else if (foo === 2) (notBlock())
			else if (foo === 3) (notBlock())
			else (notBlock())",
            None,
            None,
        ),
        (
            "if (bar = 1) {}
			else if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else if (bar === 3) {}",
            None,
            None,
        ),
        (
            "if (foo === 0) {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "if (1 === foo) {}
			else if (foo === 2) {}
			else if (3 === foo) {}",
            None,
            None,
        ),
        (
            "if (true === foo) {}
			else if (bar.bar === true) {}
			else if (true === baz()) {}",
            None,
            None,
        ),
        (
            "if (foo === ((0, 1))) {}
			else if (foo === (bar + 2)) {}
			else if (foo === (baz = 2)) {}",
            None,
            None,
        ),
        (
            r#"// Should use "foo" as discriminant
			if (foo === bar) {}
			else if (foo === bar) {}
			else if (foo === bar) {}
			5 |
			// Should use "bar" as discriminant
			if (bar === foo) {}
			else if (bar === foo) {}
			else if (foo === bar) {}"#,
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else if (foo === 4) {}
			else if (foo === 5) {}
			else if (foo === 6) {}
			else if (foo === 7) {}
			else if (foo === 8) {}
			else if (foo === 9) {}
			10 | else if (foo === 10) {}
			11 | else if (foo === 11) {}
			12 | else if (foo === 12) {}
			13 | else if (foo === 13) {}
			14 | else if (foo === 14) {}
			15 | else if (foo === 15) {}
			16 | else if (foo === 16) {}
			17 | else if (foo === 17) {}
			18 | else if (foo === 18) {}
			19 | else if (foo === 19) {}
			20 | else if (foo === 20) {}
			21 | else if (foo === 21) {}
			22 | else if (foo === 22) {}
			23 | else if (foo === 23) {}
			24 | else if (foo === 24) {}
			25 | else if (foo === 25) {}
			26 | else if (foo === 26) {}
			27 | else if (foo === 27) {}
			28 | else if (foo === 28) {}
			29 | else if (foo === 29) {}
			30 | else if (foo === 30) {}
			31 | else if (foo === 31) {}
			32 | else if (foo === 32) {}
			33 | else if (foo === 33) {}
			34 | else if (foo === 34) {}
			35 | else if (foo === 35) {}
			36 | else if (foo === 36) {}
			37 | else if (foo === 37) {}
			38 | else if (foo === 38) {}
			39 | else if (foo === 39) {}
			40 | else if (foo === 40) {}
			41 | else if (foo === 41) {}
			42 | else if (foo === 42) {}
			43 | else if (foo === 43) {}
			44 | else if (foo === 44) {}
			45 | else if (foo === 45) {}
			46 | else if (foo === 46) {}
			47 | else if (foo === 47) {}
			48 | else if (foo === 48) {}
			49 | else if (foo === 49) {}
			50 | else if (foo === 50) {}
			51 | else {}",
            None,
            None,
        ),
        (
            "if (foo === 1) {}
			else if ((foo === 2 || foo === 3) || (foo === 4)) {}
			else if (foo === 5) {}",
            None,
            None,
        ),
        (
            "function foo() {
				for (const a of b) {
					if (foo === 1) {
						return 1;
					} else if (foo === 2) {
						throw new Error();
					} else if (foo === 3) {
						alert(foo);
					} else {
			10 | 			console.log('wow');
			11 | 		}
			12 | 	}
			13 | }",
            None,
            None,
        ),
        (
            "function foo() {
				return bar.map(foo => {
					if (foo === 1) return foo;
					else if (foo === 2) throw new Error();
					else if (foo === 3) foo++
					else console.log('wow');
				})
			}",
            None,
            None,
        ),
        (
            "if (one) {}
			else if (foo === 1) {}
			else if (foo === 2) {}
			else if (foo === 3) {}
			else if (two) {}
			else if (bar === 1) {}
			else if (bar === 2) {}
			else if (bar === 3) {}
			else if (foo === 1) {}
			10 | else if (foo === 2) {}
			11 | else if (foo === 3) {}",
            None,
            None,
        ),
        (
            r#"if (foo.baz === 1) {}
			else if (foo['baz'] === 2) {}
			else if (foo["ba" + 'z'] === 3) {}"#,
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
					for (const foo of bar) {
						break;
					}
				} else if (foo === 2) {
				} else if (foo === 3) {
				}
			}",
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
					break;
				} else if (foo === 2) {
				} else if (foo === 3) {
				}
			}",
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
				} else if (foo === 2) {
					break;
				} else if (foo === 3) {
				}
			}",
            None,
            None,
        ),
        (
            "while (bar) {
				if (foo === 1) {
				} else if (foo === 2) {
				} else if (foo === 3) {
					if (a) {
						if (b) {
							if (c) {
								break;
							}
			10 | 			}
			11 | 		}
			12 | 	}
			13 | }",
            None,
            None,
        ),
        (
            "switch (bar) {
				case 'bar':
					if (foo === 1) {
					} else if (foo === 2) {
					} else if (foo === 3) {
						break;
					}
			}",
            None,
            None,
        ),
        (
            r#"function unicorn() {
				if (foo === 1) return 1;
				else if (foo === 2) throw new Error("");
				else if (foo === 3) process.exit(1);
				else if (foo === 4) {}
				else if (foo === 5) ;
				else if (foo === 6) {
					return 6;
					// Already unreachable
			10 | 		call();
			11 | 	}
			12 | 	else if (foo === 7) {
			13 | 		return 7;
			14 | 		// EmptyStatement after return
			15 | 		;;;;;;
			16 | 	}
			17 | 	else if (foo === 8) {
			18 | 		return 8;
			19 | 		// FunctionDeclaration after return
			20 | 		function afterReturn() {}
			21 | 	}
			22 | 	else if (foo === 9) {
			23 | 		return 9;
			24 | 		// FunctionExpression after return
			25 | 		const afterReturn = function afterReturn() {return 9}
			26 | 	}
			27 | 	else if (foo === 10) {
			28 | 		{{{
			29 | 			return 10;
			30 | 		};};};
			31 | 	}
			32 | 	else if (foo === 11) {
			33 | 		return 11;
			34 |
			35 | 		{{{
			36 | 			;;;
			37 | 			function afterReturn() {}
			38 | 			;;;
			39 | 			function afterReturn2() {}
			40 | 			;;;
			41 | 		}}}
			42 | 	}
			43 | 	else if (foo === 12) {
			44 | 		return twelve;
			45 | 		var twelve = 12;
			46 | 	}
			47 | 	else return 'default';
			48 | }"#,
            None,
            None,
        ),
        (
            "function unicorn() {
				if (foo === 1) {
					if (true) {
						throw error;
					} else {
						return false;
					}
				}
				else if (foo === 2) {
			10 | 		if (true) {
			11 | 			throw error;
			12 | 		}
			13 | 	// no else, need break
			14 | 	}
			15 | 	else if (foo === 3) {
			16 | 		if (a) {
			17 | 			return a;
			18 | 		} else if (b) {
			19 | 			return b;
			20 | 		} else if (c) {
			21 | 			return c;
			22 | 		} else if (d) {
			23 | 			if (dd) {
			24 | 				return dd;
			25 | 			} else {
			26 | 				return dd;
			27 | 			}
			28 | 		} else {
			29 | 			return f;
			30 | 		}
			31 | 	}
			32 | 	else if (foo === 4) {
			33 | 		if (a) {
			34 | 			return a;
			35 | 		} else if (b) {
			36 | 			return b;
			37 | 		} else if (c) {
			38 | 			return c;
			39 | 		} else if (d) {
			40 | 			return e;
			41 | 		} // here
			42 | 	// missing else deep inside, need break
			43 | 	}
			44 | 	else if (foo === 5) {
			45 | 		if (a) {
			46 | 			return a;
			47 | 		} else if (b) {
			48 | 			return b;
			49 | 		} else if (c) {
			50 | 			return c;
			51 | 		} else if (d) {
			52 | 			if (dd) {
			53 | 				return dd;
			54 | 			} else if (de) {
			55 | 				return de;
			56 | 			} // here
			57 | 		} else {
			58 | 			return f;
			59 | 		}
			60 | 	// missing else deep inside, need break
			61 | 	}
			62 | 	else if (foo === 6) {
			63 | 		if (a) {
			64 | 			return a;
			65 | 		} else if (b) {
			66 | 			return b;
			67 | 		} else if (c) {
			68 | 			// here
			69 | 		} else if (d) {
			70 | 			return e;
			71 | 		} else {
			72 | 			return f;
			73 | 		}
			74 | 	// missing one return, need break
			75 | 	}
			76 | 	else if (foo === 7) {
			77 | 		if (a) return a;
			78 | 		else if (b) {
			79 | 			return b;;;;;
			80 | 		} else if (c) {
			81 | 			return c;
			82 | 			function x() {}
			83 | 		} else if (d) {
			84 | 			return e;
			85 | 		} else {
			86 | 			return f;
			87 | 		}
			88 | 	}
			89 | }",
            None,
            None,
        ),
        (
            "Options:
			- minimumCases: 2
			Code:
			if (foo === 1) {}
			else if (foo === 2) {}",
            None,
            None,
        ),
        (
            "Options:
			- minimumCases: 2
			Code:
			if (foo === 1) {}
			else if (foo === 2) {}
			else {}",
            None,
            None,
        ),
        (
            "Options:
			- emptyDefaultCase: 'no-default-comment'
			Code:
			function foo() {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "Options:
			- emptyDefaultCase: 'do-nothing-comment'
			Code:
			function foo() {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
        (
            "Options:
			- emptyDefaultCase: 'no-default-case'
			Code:
			function foo() {
				if (foo === 1) {}
				else if (foo === 2) {}
				else if (foo === 3) {}
			}",
            None,
            None,
        ),
    ];

    Tester::new(PreferSwitch::NAME, PreferSwitch::PLUGIN, pass, fail).test_and_snapshot();
}
