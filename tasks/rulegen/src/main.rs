#![expect(clippy::print_stdout, clippy::print_stderr, clippy::disallowed_methods)]
use std::fmt::Write as _;
use std::{
    borrow::Cow,
    fmt::{self, Display, Formatter},
};

use convert_case::{Case, Casing};
use lazy_regex::regex;
use oxc_allocator::{Allocator, CloneIn};
use oxc_ast::ast::{
    Argument, ArrayExpression, ArrayExpressionElement, AssignmentTarget, CallExpression,
    Expression, ExpressionStatement, IdentifierName, ObjectExpression, ObjectProperty,
    ObjectPropertyKind, Program, PropertyKey, Statement, StaticMemberExpression, StringLiteral,
    TaggedTemplateExpression, TemplateLiteral,
};
use oxc_ast_visit::Visit;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::Serialize;

mod json;
mod template;
mod util;

const ESLINT_TEST_PATH: &str =
    "https://raw.githubusercontent.com/eslint/eslint/main/tests/lib/rules";
const ESLINT_RULES_PATH: &str = "https://raw.githubusercontent.com/eslint/eslint/main/lib/rules";

const JEST_TEST_PATH: &str =
    "https://raw.githubusercontent.com/jest-community/eslint-plugin-jest/main/src/rules/__tests__";
const JEST_RULES_PATH: &str =
    "https://raw.githubusercontent.com/jest-community/eslint-plugin-jest/main/src/rules";

const TYPESCRIPT_ESLINT_TEST_PATH: &str = "https://raw.githubusercontent.com/typescript-eslint/typescript-eslint/main/packages/eslint-plugin/tests/rules";
const TYPESCRIPT_ESLINT_RULES_PATH: &str = "https://raw.githubusercontent.com/typescript-eslint/typescript-eslint/main/packages/eslint-plugin/src/rules";

const UNICORN_TEST_PATH: &str =
    "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/main/test";
const UNICORN_RULES_PATH: &str =
    "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/main/rules";
const UNICORN_SNAPSHOT_PATH: &str =
    "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/main/test/snapshots";

const IMPORT_TEST_PATH: &str =
    "https://raw.githubusercontent.com/import-js/eslint-plugin-import/main/tests/src/rules";
const IMPORT_RULES_PATH: &str =
    "https://raw.githubusercontent.com/import-js/eslint-plugin-import/main/src/rules";

const REACT_TEST_PATH: &str =
    "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-react/master/tests/lib/rules";
const REACT_RULES_PATH: &str =
    "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-react/master/lib/rules";

const JSX_A11Y_TEST_PATH: &str =
    "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-jsx-a11y/main/__tests__/src/rules";
const JSX_A11Y_RULES_PATH: &str =
    "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-jsx-a11y/main/src/rules";

const NEXT_JS_TEST_PATH: &str = "https://raw.githubusercontent.com/vercel/next.js/canary/packages/eslint-plugin-next/tests/lib/rules";
const NEXT_JS_RULES_PATH: &str = "https://raw.githubusercontent.com/vercel/next.js/canary/packages/eslint-plugin-next/dist/rules";

const JSDOC_TEST_PATH: &str =
    "https://raw.githubusercontent.com/gajus/eslint-plugin-jsdoc/main/test/rules/assertions";
const JSDOC_RULES_PATH: &str =
    "https://raw.githubusercontent.com/gajus/eslint-plugin-jsdoc/main/src/rules";

const REACT_PERF_TEST_PATH: &str =
    "https://raw.githubusercontent.com/perf-tools/react-perf/master/tests/lib/rules";
const REACT_PERF_RULES_PATH: &str =
    "https://raw.githubusercontent.com/perf-tools/react-perf/master/lib/rules";

const NODE_TEST_PATH: &str =
    "https://raw.githubusercontent.com/eslint-community/eslint-plugin-n/master/tests/lib/rules";
const NODE_RULES_PATH: &str =
    "https://raw.githubusercontent.com/eslint-community/eslint-plugin-n/master/lib/rules";

const PROMISE_TEST_PATH: &str =
    "https://raw.githubusercontent.com/eslint-community/eslint-plugin-promise/main/__tests__";
const PROMISE_RULES_PATH: &str =
    "https://raw.githubusercontent.com/eslint-community/eslint-plugin-promise/main/rules";

const VITEST_TEST_PATH: &str =
    "https://raw.githubusercontent.com/veritem/eslint-plugin-vitest/main/tests";
const VITEST_RULES_PATH: &str =
    "https://raw.githubusercontent.com/veritem/eslint-plugin-vitest/main/src/rules";

const REGEXP_TEST_PATH: &str = "https://raw.githubusercontent.com/ota-meshi/eslint-plugin-regexp/refs/heads/master/tests/lib/rules";
const REGEXP_RULES_PATH: &str =
    "https://raw.githubusercontent.com/ota-meshi/eslint-plugin-regexp/refs/heads/master/lib/rules";
const REGEXP_SNAPSHOT_PATH: &str = "https://raw.githubusercontent.com/ota-meshi/eslint-plugin-regexp/refs/heads/master/tests/lib/rules/__snapshots__";

const VUE_TEST_PATH: &str =
    "https://raw.githubusercontent.com/vuejs/eslint-plugin-vue/master/tests/lib/rules/";
const VUE_RULES_PATH: &str =
    "https://raw.githubusercontent.com/vuejs/eslint-plugin-vue/master/lib/rules/";

// MD Docs URLs for plugins with eslint-doc-generator
// These plugins generate structured .md documentation that we can parse
const ESLINT_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/eslint/eslint/main/docs/src/rules";
const REACT_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-react/master/docs/rules";
const IMPORT_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/import-js/eslint-plugin-import/main/docs/rules";
const JSX_A11Y_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-jsx-a11y/main/docs/rules";
const JSDOC_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/gajus/eslint-plugin-jsdoc/main/docs/rules";
const N_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/eslint-community/eslint-plugin-n/master/docs/rules";
const UNICORN_DOCS_PATH: &str =
    "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/main/docs/rules";

struct TestCase {
    source_text: String,
    code: Option<String>,
    output: Option<String>,
    group_comment: Option<String>,
    config: Option<String>,
    settings: Option<String>,
    filename: Option<String>,
    language_options: Option<String>,
}

impl TestCase {
    fn new(source_text: &str, arg: &Expression<'_>) -> Self {
        let mut test_case = Self {
            source_text: source_text.to_string(),
            code: None,
            output: None,
            group_comment: None,
            config: None,
            settings: None,
            filename: None,
            language_options: None,
        };
        test_case.visit_expression(arg);
        test_case
    }

    fn with_group_comment(mut self, comment: String) -> Self {
        self.group_comment = Some(comment);
        self
    }

    fn code(&self, need_config: bool, need_settings: bool, need_filename: bool) -> String {
        self.code
            .as_ref()
            .map(|code| {
                let code_str = format_code_snippet(code);
                let config = self.config.as_ref().map_or_else(
                    || "None".to_string(),
                    |config| format!("Some(serde_json::json!({config}))"),
                );
                let settings = self.settings.as_ref().map_or_else(
                    || "None".to_string(),
                    |settings| format!(r#"Some(serde_json::json!({{ "settings": {settings} }}))"#),
                );
                let filename = self.filename.as_ref().map_or_else(
                    || "None".to_string(),
                    |filename| format!(r#"Some(PathBuf::from("{filename}"))"#),
                );
                let code_str = if need_filename {
                    format!("({code_str}, {config}, {settings}, {filename})")
                } else if need_settings {
                    format!("({code_str}, {config}, {settings})")
                } else if need_config {
                    format!("({code_str}, {config})")
                } else {
                    code_str
                };
                if let Some(language_options) = &self.language_options {
                    format!("{code_str}, // {language_options}")
                } else {
                    code_str
                }
            })
            .unwrap_or_default()
    }

    fn group_comment(&self) -> Option<&str> {
        self.group_comment.as_deref()
    }

    fn output(&self) -> Option<String> {
        let code = format_code_snippet(self.code.as_ref()?);
        let output = format_code_snippet(self.output.as_ref()?);
        let config = self.config.as_ref().map_or_else(
            || "None".to_string(),
            |config| format!("Some(serde_json::json!({config}))"),
        );

        // ("null==null", "null === null", None),
        Some(format!(r"({code}, {output}, {config})"))
    }
}

fn format_code_snippet(code: &str) -> String {
    let code = if code.contains('\n') {
        code.replace('\n', "\n\t\t\t").replace('\\', "\\\\").replace('\"', "\\\"")
    } else {
        code.to_string()
    };

    // Do not quote strings that are already raw strings
    if code.starts_with("r\"") || code.starts_with("r#\"") {
        return code;
    }

    // `debugger` => `debugger`
    // `"debugger"` => `r#"\"debugger\""#`
    // `\u1234` => `r#"\u1234"`
    if !code.contains('"') && !code.contains('\\') {
        return format!("\"{code}\"");
    }

    // "document.querySelector("#foo");" => r##"document.querySelector("#foo");"##
    if code.contains("\"#") {
        return format!("r##\"{code}\"##");
    }

    // 'import foo from "foo";' => r#"import foo from "foo";"#
    format!("r#\"{}\"#", code.replace("\\\"", "\""))
}

// TODO: handle `noFormat`(in typescript-eslint)
fn format_tagged_template_expression(
    tag_expr: &TaggedTemplateExpression,
    source_text: &str,
) -> Option<String> {
    if tag_expr.tag.is_specific_member_access("String", "raw") {
        tag_expr.quasi.quasis.first().map(|quasi| format!("r#\"{}\"#", quasi.value.raw))
    } else if tag_expr.tag.is_specific_id("dedent") || tag_expr.tag.is_specific_id("outdent") {
        if tag_expr.quasi.expressions.is_empty() {
            tag_expr.quasi.quasis.first().map(|quasi| util::dedent(&quasi.value.raw))
        } else {
            // Execute template literal in a sandboxed environment
            let template_source = tag_expr.quasi.span.source_text(source_text);
            execute_template_literal_sandboxed(template_source)
        }
    } else {
        tag_expr.quasi.single_quasi().map(|quasi| quasi.to_string())
    }
}

fn execute_template_literal_sandboxed(template_source: &str) -> Option<String> {
    use std::process::Command;

    // Use Node's vm module to execute in a restricted sandbox
    // Only allow pure computation - no require, fs, process, etc.
    // We wrap the template literal in an IIFE to evaluate it
    let js_code = format!(
        r#"
        const vm = require('vm');
        const sandbox = {{
            Array: Array,
            String: String,
            Number: Number,
            Object: Object,
            Math: Math,
        }};
        vm.createContext(sandbox);
        try {{
            const code = `(function() {{ return {}; }})()`;
            const result = vm.runInContext(code, sandbox, {{
                timeout: 2000,  // 2 second timeout (unified with array execution)
                displayErrors: false
            }});
            console.log(result);
        }} catch (err) {{
            process.exit(1);
        }}
        "#,
        template_source
    );

    let output = Command::new("node").arg("-e").arg(&js_code).output().ok()?;

    if output.status.success() {
        String::from_utf8(output.stdout).ok().map(|s| s.trim_end().to_string())
    } else {
        eprintln!(
            "Warning: Failed to execute template literal (skipping test): {}",
            if template_source.len() > 60 {
                format!("{}...", &template_source[..60])
            } else {
                template_source.to_string()
            }
        );
        None
    }
}

/// Execute array expression (with .map, spread, etc.) and return JSON array of test cases
/// Returns None if execution fails or times out
fn execute_array_expression_sandboxed(array_source: &str) -> Option<Vec<String>> {
    use std::process::Command;

    // Expand sandbox to allow array methods
    let js_code = format!(
        r#"
        const vm = require('vm');
        const sandbox = {{
            Array: Array,
            String: String,
            Number: Number,
            Object: Object,
            Math: Math,
            Boolean: Boolean,
            JSON: JSON,
        }};
        vm.createContext(sandbox);
        try {{
            const code = `JSON.stringify({})`;
            const result = vm.runInContext(code, sandbox, {{
                timeout: 2000,  // 2 second timeout for array operations
                displayErrors: false
            }});
            console.log(result);
        }} catch (err) {{
            process.exit(1);
        }}
        "#,
        array_source
    );

    let output = Command::new("node").arg("-e").arg(&js_code).output().ok()?;

    if output.status.success() {
        let json_str = String::from_utf8(output.stdout).ok()?;
        let json_str = json_str.trim();

        // Parse JSON array
        serde_json::from_str::<Vec<serde_json::Value>>(json_str).ok().map(|values| {
            values
                .into_iter()
                .filter_map(|v| {
                    // Convert JSON value to string representation
                    match v {
                        serde_json::Value::String(s) => Some(s),
                        serde_json::Value::Object(_) => {
                            // Return JSON object as string
                            serde_json::to_string(&v).ok()
                        }
                        _ => None,
                    }
                })
                .collect()
        })
    } else {
        None
    }
}

impl<'a> Visit<'a> for TestCase {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        match expr {
            Expression::StringLiteral(lit) => self.visit_string_literal(lit),
            Expression::TemplateLiteral(lit) => self.visit_template_literal(lit),
            Expression::ObjectExpression(obj_expr) => self.visit_object_expression(obj_expr),
            Expression::CallExpression(call_expr) => self.visit_call_expression(call_expr),
            Expression::TaggedTemplateExpression(tag_expr) => {
                self.visit_tagged_template_expression(tag_expr);
            }
            _ => {}
        }
    }

    fn visit_call_expression(&mut self, expr: &CallExpression<'a>) {
        // Handle helper calls like testCase(...), testCaseWithOptions(...), testManyCases(...)
        if let Some(ident) = expr.callee.as_identifier() {
            let name = &ident.name;
            if name == "testCase" || name == "testCaseWithOptions" || name == "testManyCases" {
                // Extract arguments
                let args = &expr.arguments;
                // arg0: filename (string or undefined)
                let filename = args.get(0).and_then(|a| match a {
                    Argument::StringLiteral(s) => Some(s.value.as_str()),
                    _ => None,
                });
                // arg1: chosenCase or errorMessage or chosenCases
                let second = args.get(1);
                // arg2: options or errorMessage
                let third = args.get(2);

                // Build options JSON if present (either second or third could be the options)
                let mut options_json: Option<String> = None;
                if name == "testCaseWithOptions" {
                    if let Some(Argument::ArrayExpression(array_expr)) = third {
                        let span = array_expr.span();
                        let text = span.source_text(self.source_text);
                        options_json = Some(json::convert_config_to_json_literal(text));
                    }
                } else if name == "testManyCases" {
                    if let Some(arg) = second {
                        match arg {
                            Argument::ObjectExpression(obj) | Argument::ArrayExpression(obj) => {
                                let span = arg.span();
                                let text = span.source_text(self.source_text);
                                options_json = Some(json::convert_config_to_json_literal(text));
                            }
                            _ => {}
                        }
                    }
                    // if none provided, leave options_json None
                } else if name == "testCase" {
                    // second arg is chosenCase string
                    if let Some(Argument::StringLiteral(s)) = second {
                        let cases_obj = format!("[{{\"case\": \"{}\"}}]", s.value);
                        options_json = Some(cases_obj);
                    }
                }

                // Set code and filename like testCaseWithOptions does
                if let Some(fname) = filename {
                    self.code = Some(format!("/* Filename {} */", fname));
                    self.filename = Some(fname.to_string());
                } else {
                    // Keep code as comment with undefined placeholder to preserve snapshot style
                    self.code = Some("/* Filename undefined */".to_string());
                }

                if let Some(opts) = options_json {
                    // opts may already be a JSON array literal; convert to expected serde JSON
                    self.config = Some(opts);
                }

                return;
            }
        }

        if let Some(member_expr) = expr.callee.as_member_expression()
            && let Expression::ArrayExpression(array_expr) = member_expr.object()
        {
            // ['class A {', '}'].join('\n')
            let mut code = String::new();
            for arg in &array_expr.elements {
                let ArrayExpressionElement::StringLiteral(lit) = arg else {
                    continue;
                };
                code.push_str(lit.value.as_str());
                code.push('\n');
            }
            self.code = Some(code);
            self.config = None;
        }
    }

    fn visit_object_expression(&mut self, expr: &ObjectExpression<'a>) {
        for obj_prop in &expr.properties {
            match obj_prop {
                ObjectPropertyKind::ObjectProperty(prop) => match &prop.key {
                    PropertyKey::StaticIdentifier(ident) if ident.name == "code" => {
                        self.code = match &prop.value {
                            Expression::StringLiteral(s) => Some(s.value.to_string()),
                            Expression::TaggedTemplateExpression(tag_expr) => {
                                format_tagged_template_expression(tag_expr, &self.source_text)
                            }
                            Expression::TemplateLiteral(tag_expr) => {
                                tag_expr.single_quasi().map(|quasi| quasi.to_string())
                            }
                            // handle code like ["{", "a: 1", "}"].join("\n")
                            Expression::CallExpression(call_expr) => {
                                if !call_expr.arguments.first().is_some_and(|arg|  matches!(arg, Argument::StringLiteral(string) if string.value == "\n")) {
                                    continue;
                                }
                                let Expression::StaticMemberExpression(member) = &call_expr.callee
                                else {
                                    continue;
                                };
                                if member.property.name != "join" {
                                    continue;
                                }
                                let Expression::ArrayExpression(array_expr) = &member.object else {
                                    continue;
                                };
                                Some(
                                    array_expr
                                        .elements
                                        .iter()
                                        .map(|arg| match arg {
                                            ArrayExpressionElement::StringLiteral(string) => {
                                                string.value.as_str()
                                            }
                                            _ => "",
                                        })
                                        .collect::<Vec<_>>()
                                        .join("\n"),
                                )
                            }
                            _ => continue,
                        }
                    }
                    PropertyKey::StaticIdentifier(ident) if ident.name == "output" => {
                        self.output = match &prop.value {
                            Expression::StringLiteral(s) => Some(s.value.to_string()),
                            Expression::TaggedTemplateExpression(tag_expr) => {
                                format_tagged_template_expression(tag_expr, &self.source_text)
                            }
                            Expression::TemplateLiteral(tag_expr) => {
                                tag_expr.single_quasi().map(|quasi| quasi.to_string())
                            }
                            _ => None,
                        }
                    }
                    PropertyKey::StaticIdentifier(ident) if ident.name == "options" => {
                        let span = prop.value.span();
                        let option_text = &self.source_text[span.start as usize..span.end as usize];
                        self.config = Some(json::convert_config_to_json_literal(option_text));
                    }
                    PropertyKey::StaticIdentifier(ident) if ident.name == "settings" => {
                        let span = prop.value.span();
                        let setting_text = span.source_text(&self.source_text);
                        self.settings = Some(json::convert_config_to_json_literal(setting_text));
                    }
                    PropertyKey::StaticIdentifier(ident) if ident.name == "filename" => {
                        let span = prop.value.span();
                        let filename = span.source_text(&self.source_text);
                        // trim quotes
                        let filename = filename.trim_matches('"').trim_matches('\'');
                        self.filename = Some(filename.to_string());
                    }
                    PropertyKey::StaticIdentifier(ident) if ident.name == "languageOptions" => {
                        let span = prop.value.span();
                        let language_options = span.source_text(&self.source_text);
                        let language_options =
                            json::convert_config_to_json_literal(language_options);
                        self.language_options = Some(language_options);
                    }
                    _ => {}
                },
                ObjectPropertyKind::SpreadProperty(_) => {}
            }
        }
    }

    fn visit_template_literal(&mut self, lit: &TemplateLiteral<'a>) {
        self.code = Some(
            lit.single_quasi()
                .expect("Expected template literal to have a single quasi")
                .to_string(),
        );
        self.config = None;
    }

    fn visit_string_literal(&mut self, lit: &StringLiteral) {
        self.code = Some(lit.value.to_string());
        self.config = None;
    }

    fn visit_tagged_template_expression(&mut self, expr: &TaggedTemplateExpression<'a>) {
        self.code = format_tagged_template_expression(expr, &self.source_text);
        self.config = None;
    }
}

#[derive(Serialize)]
pub struct Context {
    pub mod_name: String,
    pub kebab_rule_name: String,
    pub pascal_rule_name: String,
    pub snake_rule_name: String,
    pub pass_cases: String,
    pub fail_cases: String,
    pub fix_cases: Option<String>,
    has_filename: bool,
    /// Language examples are written in.
    ///
    /// Should be `"js"`, `"jsx"`, `"ts"`, `"tsx"`. Defaults to `"js"`.
    language: Cow<'static, str>,
    rule_config: Option<String>,
    rule_config_tuple: Option<String>,
    has_hash_map: bool,
    has_hash_set: bool,
}

impl Context {
    fn new(plugin_name: RuleKind, rule_name: &str, pass_cases: String, fail_cases: String) -> Self {
        let pascal_rule_name = rule_name.to_case(Case::Pascal);
        let kebab_rule_name = rule_name.to_case(Case::Kebab);
        let underscore_rule_name = rule_name.to_case(Case::Snake);
        let mod_name = get_mod_name(plugin_name);

        Self {
            mod_name,
            kebab_rule_name,
            pascal_rule_name,
            snake_rule_name: underscore_rule_name,
            pass_cases,
            fail_cases,
            fix_cases: None,
            has_filename: false,
            language: Cow::Borrowed("js"),
            rule_config: None,
            rule_config_tuple: None,
            has_hash_map: false,
            has_hash_set: false,
        }
    }

    fn with_filename(mut self, has_filename: bool) -> Self {
        self.has_filename = has_filename;
        self
    }

    fn with_fix_cases(mut self, fix_cases: String) -> Self {
        self.fix_cases = Some(fix_cases);
        self
    }

    fn with_language<S: Into<Cow<'static, str>>>(mut self, language: S) -> Self {
        self.language = language.into();
        self
    }

    fn with_rule_config(
        mut self,
        rule_config: String,
        rule_config_tuple: String,
        has_hash_map: bool,
        has_hash_set: bool,
    ) -> Self {
        self.rule_config = Some(rule_config);
        self.rule_config_tuple = Some(rule_config_tuple);
        self.has_hash_map = has_hash_map;
        self.has_hash_set = has_hash_set;
        self
    }
}

struct State<'a> {
    source_text: &'a str,
    allocator: &'a Allocator,
    valid_tests: Vec<&'a Expression<'a>>,
    invalid_tests: Vec<&'a Expression<'a>>,
    expression_to_group_comment_map: FxHashMap<Span, String>,
    group_comment_stack: Vec<String>,
    skipped_valid_tests: Vec<(String, String)>, // (reason, source_code)
    skipped_invalid_tests: Vec<(String, String)>, // (reason, source_code)
}

impl<'a> State<'a> {
    fn new(source_text: &'a str, allocator: &'a Allocator) -> Self {
        Self {
            source_text,
            allocator,
            valid_tests: vec![],
            invalid_tests: vec![],
            expression_to_group_comment_map: FxHashMap::default(),
            group_comment_stack: vec![],
            skipped_valid_tests: vec![],
            skipped_invalid_tests: vec![],
        }
    }

    fn pass_cases(&self) -> Vec<TestCase> {
        self.get_test_cases(&self.valid_tests)
    }

    fn fail_cases(&self) -> Vec<TestCase> {
        self.get_test_cases(&self.invalid_tests)
    }

    fn get_test_cases(&self, tests: &[&'a Expression<'a>]) -> Vec<TestCase> {
        tests
            .iter()
            .map(|arg| {
                let case = TestCase::new(self.source_text, arg);
                if let Some(group_comment) = self.expression_to_group_comment_map.get(&arg.span()) {
                    case.with_group_comment(group_comment.clone())
                } else {
                    case
                }
            })
            .collect::<Vec<_>>()
    }

    fn get_comment(&self) -> String {
        self.group_comment_stack.join(" ")
    }

    /// Parse a test string and add it as a valid test
    /// Returns true if successful, false if parsing failed
    fn parse_and_add_valid_test(&mut self, test_str: &str) -> bool {
        // Simple approach: wrap in array, parse, extract, clone
        let wrapped = format!("[{}]", test_str);
        let source_type = SourceType::default();

        // Parse with new allocator scope
        let temp_allocator = Allocator::default();
        let ret = Parser::new(&temp_allocator, &wrapped, source_type).parse();

        if !ret.errors.is_empty() {
            return false;
        }

        // Extract and clone the expression before allocator is dropped
        if let Some(Statement::ExpressionStatement(expr_stmt)) = ret.program.body.first() {
            if let Expression::ArrayExpression(array_expr) = &expr_stmt.expression {
                if let Some(first_elem) = array_expr.elements.first() {
                    if let Some(expr) = first_elem.as_expression() {
                        // Clone and allocate in State's allocator
                        let cloned_expr = expr.clone_in(self.allocator);
                        let expr_ref = self.allocator.alloc(cloned_expr);
                        self.add_valid_test(expr_ref);
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Parse a test string and add it as an invalid test
    /// Returns true if successful, false if parsing failed
    fn parse_and_add_invalid_test(&mut self, test_str: &str) -> bool {
        let wrapped = format!("[{}]", test_str);
        let source_type = SourceType::default();

        let temp_allocator = Allocator::default();
        let ret = Parser::new(&temp_allocator, &wrapped, source_type).parse();

        if !ret.errors.is_empty() {
            return false;
        }

        if let Some(Statement::ExpressionStatement(expr_stmt)) = ret.program.body.first() {
            if let Expression::ArrayExpression(array_expr) = &expr_stmt.expression {
                if let Some(first_elem) = array_expr.elements.first() {
                    if let Some(expr) = first_elem.as_expression() {
                        let cloned_expr = expr.clone_in(self.allocator);
                        let expr_ref = self.allocator.alloc(cloned_expr);
                        self.add_invalid_test(expr_ref);
                        return true;
                    }
                }
            }
        }

        false
    }

    fn add_valid_test(&mut self, expr: &'a Expression<'a>) {
        self.valid_tests.push(expr);
        self.expression_to_group_comment_map.insert(expr.span(), self.get_comment());
    }

    fn add_invalid_test(&mut self, expr: &'a Expression<'a>) {
        self.invalid_tests.push(expr);
        self.expression_to_group_comment_map.insert(expr.span(), self.get_comment());
    }
}

impl<'a> Visit<'a> for State<'a> {
    fn visit_program(&mut self, program: &Program<'a>) {
        for stmt in &program.body {
            self.visit_statement(stmt);
        }
    }

    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        match stmt {
            Statement::ExpressionStatement(expr_stmt) => self.visit_expression_statement(expr_stmt),
            // for eslint-plugin-jsdoc
            Statement::ExportDefaultDeclaration(export_decl) => {
                if let Some(Expression::ObjectExpression(obj_expr)) = &export_decl
                    .declaration
                    .as_expression()
                    .map(oxc_ast::ast::Expression::get_inner_expression)
                {
                    self.visit_object_expression(obj_expr);
                }
            }
            _ => {}
        }
    }

    fn visit_expression_statement(&mut self, stmt: &ExpressionStatement<'a>) {
        self.visit_expression(&stmt.expression);
    }

    fn visit_call_expression(&mut self, expr: &CallExpression<'a>) {
        let mut pushed = false;
        if let Expression::Identifier(ident) = &expr.callee {
            // Add describe's first parameter as part group comment
            // e.g. for `describe('valid', () => { ... })`, the group comment will be "valid"
            if ident.name == "describe"
                && let Some(Argument::StringLiteral(lit)) = expr.arguments.first()
            {
                pushed = true;
                self.group_comment_stack.push(lit.value.to_string());
            }
            // AVA-style `test({ valid: [...], invalid: [...] })` should parse the object
            else if ident.name == "test" {
                if let Some(Argument::ObjectExpression(obj_expr)) = expr.arguments.first() {
                    // Visit the object expression to collect `valid`/`invalid` arrays
                    self.visit_object_expression(obj_expr);
                    return;
                }
            }
        } else if let Expression::StaticMemberExpression(member_expr) = &expr.callee {
            // Handle test.snapshot({ ... })
            if let Expression::Identifier(obj) = &member_expr.object
                && obj.name == "test"
            {
                // Ignore `test.snapshot(...)` in JS parsing — snapshots are taken from .md
                if member_expr.property.name == "snapshot" {
                    return;
                }
                // other static member usages fallthrough
            }
        }

        for arg in &expr.arguments {
            self.visit_argument(arg);
        }

        if pushed {
            self.group_comment_stack.pop();
        }

        self.visit_expression(&expr.callee);
    }

    fn visit_object_property(&mut self, prop: &ObjectProperty<'a>) {
        let PropertyKey::StaticIdentifier(ident) = &prop.key else { return };
        match ident.name.as_str() {
            "valid" => {
                if let Expression::ArrayExpression(array_expr) = &prop.value {
                    let array_expr = self.alloc(array_expr);
                    for arg in &array_expr.elements {
                        if let Some(expr) = arg.as_expression() {
                            self.add_valid_test(expr);
                        } else {
                            // SpreadElement - try to execute and expand
                            let span = arg.span();
                            let source = span.source_text(self.source_text);

                            // Try to execute the spread expression
                            if let Some(expanded_tests) = execute_array_expression_sandboxed(source)
                            {
                                // Successfully expanded! Parse and add each test
                                let num_tests = expanded_tests.len();
                                let mut added_count = 0;
                                let mut failed_count = 0;

                                for test_str in expanded_tests {
                                    if self.parse_and_add_valid_test(&test_str) {
                                        added_count += 1;
                                    } else {
                                        failed_count += 1;
                                    }
                                }

                                if added_count > 0 {
                                    eprintln!(
                                        "✓ Expanded SpreadElement: added {}/{} tests from {}",
                                        added_count,
                                        num_tests,
                                        if source.len() > 50 {
                                            format!("{}...", &source[..50])
                                        } else {
                                            source.to_string()
                                        }
                                    );
                                }

                                // If some tests failed to parse, note it
                                if failed_count > 0 {
                                    self.skipped_valid_tests.push((
                                        format!("SpreadElement (expanded {} tests, but {} failed to parse)", num_tests, failed_count),
                                        source.to_string()
                                    ));
                                }
                            } else {
                                // Execution failed - fall back to enhanced FIXME
                                self.skipped_valid_tests
                                    .push(("SpreadElement".to_string(), source.to_string()));
                            }
                        }
                    }
                } else if let Expression::CallExpression(call_expr) = &prop.value {
                    // Handle array.map(...) or array.flatMap(...) style expansions like
                    // ['a','b'].map(x => ({ code: `...`, filename: x }))
                    let span = prop.value.span();
                    let source = span.source_text(self.source_text);
                    if let Some(expanded_tests) = execute_array_expression_sandboxed(source) {
                        let mut added = 0;
                        let mut failed = 0;
                        for test_str in expanded_tests {
                            if self.parse_and_add_valid_test(&test_str) { added += 1; } else { failed += 1; }
                        }
                        if added > 0 {
                            eprintln!(
                                "✓ Expanded map/flatMap: added {}/{} tests from {}",
                                added,
                                added + failed,
                                if source.len() > 50 { format!("{}...", &source[..50]) } else { source.to_string() }
                            );
                        }
                        if failed > 0 {
                            self.skipped_valid_tests.push((format!("map/flatMap (expanded {} tests, but {} failed to parse)", added+failed, failed), source.to_string()));
                        }
                    }
                }

                // for eslint-plugin-jsx-a11y
                if let Some(args) = find_parser_arguments(&prop.value).map(|args| self.alloc(args))
                {
                    for arg in args {
                        if let Some(expr) = arg.as_expression() {
                            self.add_valid_test(expr);
                        }
                    }
                }

                if let Expression::CallExpression(call_expr) = &prop.value
                    && call_expr.callee.is_member_expression()
                {
                    // for eslint-plugin-react
                    if let Some(Argument::ArrayExpression(array_expr)) = call_expr.arguments.first()
                    {
                        let array_expr = self.alloc(array_expr);
                        for arg in &array_expr.elements {
                            if let Some(expr) = arg.as_expression() {
                                self.add_valid_test(expr);
                            }
                        }
                    } else {
                        let span = prop.value.span();
                        let source = span.source_text(self.source_text).to_string();
                        self.skipped_valid_tests
                            .push(("Complex CallExpression".to_string(), source));
                    }
                }
            }
            "invalid" => {
                if let Expression::ArrayExpression(array_expr) = &prop.value {
                    let array_expr = self.alloc(array_expr);
                    for arg in &array_expr.elements {
                        if let Some(expr) = arg.as_expression() {
                            self.add_invalid_test(expr);
                        } else {
                            let span = arg.span();
                            let source = span.source_text(self.source_text).to_string();
                            self.skipped_invalid_tests.push(("SpreadElement".to_string(), source));
                        }
                    }
                } else if let Expression::CallExpression(call_expr) = &prop.value {
                    // Handle array.map/... expansions for invalid tests as well
                    let span = prop.value.span();
                    let source = span.source_text(self.source_text);
                    if let Some(expanded_tests) = execute_array_expression_sandboxed(source) {
                        let mut added = 0;
                        let mut failed = 0;
                        for test_str in expanded_tests {
                            if self.parse_and_add_invalid_test(&test_str) { added += 1; } else { failed += 1; }
                        }
                        if added > 0 {
                            eprintln!(
                                "✓ Expanded map/flatMap (invalid): added {}/{} tests from {}",
                                added,
                                added + failed,
                                if source.len() > 50 { format!("{}...", &source[..50]) } else { source.to_string() }
                            );
                        }
                        if failed > 0 {
                            self.skipped_invalid_tests.push((format!("map/flatMap (expanded {} tests, but {} failed to parse)", added+failed, failed), source.to_string()));
                        }
                    }
                }
                }

                // for eslint-plugin-jsx-a11y
                if let Some(args) = find_parser_arguments(&prop.value).map(|args| self.alloc(args))
                {
                    for arg in args {
                        if let Some(expr) = arg.as_expression() {
                            self.add_invalid_test(expr);
                        }
                    }
                }

                // for eslint-plugin-react
                if let Expression::CallExpression(call_expr) = &prop.value
                    && call_expr.callee.is_member_expression()
                {
                    if let Some(Argument::ArrayExpression(array_expr)) = call_expr.arguments.first()
                    {
                        let array_expr = self.alloc(array_expr);
                        for arg in &array_expr.elements {
                            if let Some(expr) = arg.as_expression() {
                                self.add_invalid_test(expr);
                            }
                        }
                    } else {
                        let span = prop.value.span();
                        let source = span.source_text(self.source_text).to_string();
                        self.skipped_invalid_tests
                            .push(("Complex CallExpression".to_string(), source));
                    }
                }
            }
            _ => {}
        }
    }
}

fn find_parser_arguments<'a, 'b>(
    mut expr: &'b Expression<'a>,
) -> Option<&'b oxc_allocator::Vec<'a, Argument<'a>>> {
    loop {
        let Expression::CallExpression(call_expr) = expr else { return None };
        let Expression::StaticMemberExpression(static_member_expr) = &call_expr.callee else {
            return None;
        };
        let StaticMemberExpression { object, property, .. } = &**static_member_expr;
        if let Expression::Identifier(iden) = object
            && iden.name == "parsers"
            && property.name == "all"
            && let Some(arg) = call_expr.arguments.first()
        {
            if let Argument::CallExpression(call_expr) = arg {
                if call_expr.callee.is_member_expression() {
                    return Some(&call_expr.arguments);
                }
                return None;
            }
            if arg.is_expression() {
                return None;
            }
        }
        expr = object;
    }
}

#[derive(Debug, Serialize, PartialEq)]
enum RuleConfigElement {
    Enum(Vec<RuleConfigElement>),
    Object(FxHashMap<String, RuleConfigElement>),
    Map(Box<RuleConfigElement>),
    Array(Box<RuleConfigElement>),
    Set(Box<RuleConfigElement>),
    Boolean,
    StringLiteral(String),
    String,
    Number,
    Integer,
    Nullable(Box<RuleConfigElement>),
    True,
    False,
    Null,
}

struct RuleConfigOutput {
    seen_names: FxHashSet<String>,
    output: String,
    has_errors: bool,
    log_errors: bool,
    has_hash_map: bool,
    has_hash_set: bool,
}

impl RuleConfigOutput {
    fn new(log_errors: bool) -> Self {
        Self {
            seen_names: FxHashSet::default(),
            output: String::new(),
            has_errors: false,
            has_hash_map: false,
            has_hash_set: false,
            log_errors,
        }
    }

    fn log_error(&mut self, message: &str) {
        if self.log_errors {
            println!("\x1b[31m[ERROR]\x1b[0m: {message}");
        }
        self.has_errors = true;
    }

    fn extract_output(&mut self, element: &RuleConfigElement, field_name: &str) -> Option<String> {
        let (element_label, element_output) = self.extract_output_inner(element, field_name)?;
        if let Some(element_output) = element_output {
            let _ = writeln!(self.output, "\n{element_output}");
        }
        Some(element_label)
    }

    fn extract_output_inner(
        &mut self,
        element: &RuleConfigElement,
        field_name: &str,
    ) -> Option<(String, Option<String>)> {
        match element {
            RuleConfigElement::Enum(elements) => {
                let enum_name = field_name.to_case(Case::Pascal);
                let enum_name = if self.seen_names.contains(&enum_name) {
                    let mut iteration = 0;
                    loop {
                        let enum_name = format!("{enum_name}{iteration}");
                        if !self.seen_names.contains(&enum_name) {
                            break enum_name;
                        }
                        iteration += 1;
                    }
                } else {
                    enum_name
                };
                self.seen_names.insert(enum_name.clone());
                let mut output = String::new();
                output.push_str(
                    "#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]\n",
                );
                output.push_str("#[schemars(untagged, rename_all = \"camelCase\")]\n");
                let _ = writeln!(output, "enum {enum_name} {{");
                let mut unlabeled_enum_value_count = 0;
                let mut added_default = false;
                let (enum_fields, fields_output) = elements
                    .iter()
                    .filter_map(|element| match element {
                        RuleConfigElement::StringLiteral(string_literal) => {
                            let is_valid_identifier_regex = regex!(r"^[a-zA-Z_]\w*$");
                            let formatted_string_literal = string_literal.to_case(Case::Pascal);
                            if is_valid_identifier_regex.is_match(&formatted_string_literal) {
                                let rename = if formatted_string_literal.to_case(Case::Camel)
                                    == *string_literal
                                {
                                    None
                                } else {
                                    Some(format!("rename = \"{string_literal}\""))
                                };
                                Some((rename, Some(formatted_string_literal), None, None))
                            } else {
                                Some((
                                    Some(format!("rename = \"{string_literal}\"")),
                                    None,
                                    None,
                                    None,
                                ))
                            }
                        }
                        RuleConfigElement::Object(_)
                        | RuleConfigElement::Array(_)
                        | RuleConfigElement::Set(_)
                        | RuleConfigElement::Nullable(_)
                        | RuleConfigElement::Boolean
                        | RuleConfigElement::String
                        | RuleConfigElement::Number
                        | RuleConfigElement::Integer
                        | RuleConfigElement::Enum(_)
                        | RuleConfigElement::Map(_) => {
                            let (element_label, element_output) =
                                self.extract_output_inner(element, field_name)?;
                            Some((
                                None,
                                None,
                                Some(element_label),
                                element_output,
                            ))
                        }
                        RuleConfigElement::True
                        | RuleConfigElement::False
                        | RuleConfigElement::Null => {
                            self.log_error(&format!("Unhandled enum element: {element:?}"));
                            None
                        }
                    })
                    .fold(
                        (String::new(), String::new()),
                        |(mut enum_fields, mut enum_value_output),
                         (schemars_tag, enum_label, enum_value, element_output)| {
                            let mut schemars_tags = vec![];
                            if let Some(serde_tag) = schemars_tag {
                                schemars_tags.push(serde_tag);
                            }
                            if !schemars_tags.is_empty() {
                                let _ = writeln!(
                                    enum_fields,
                                    "    #[schemars({})]",
                                    schemars_tags.join(", ")
                                );
                            }
                            // Bogus default tag, but allows generated code to compile.
                            // Complicated enum values need a default value, so only add the bogus tag
                            // if it's easy.
                            if enum_value.is_none() && !added_default {
                                let _ = writeln!(enum_fields, "    #[default]");
                                added_default = true;
                            }
                            let enum_label = enum_label.unwrap_or_else(|| {
                                unlabeled_enum_value_count += 1;
                                format!("Unlabeled{unlabeled_enum_value_count}")
                            });
                            let _ = writeln!(enum_fields, "    {enum_label}{},", if let Some(enum_value) = enum_value { format!("({enum_value})") } else { String::new() });
                            if let Some(element_output) = element_output {
                                let _ = writeln!(enum_value_output, "\n{element_output}");
                            }
                            (enum_fields, enum_value_output)
                        },
                    );

                let _ = writeln!(output, "{enum_fields}\n}}\n{fields_output}\n");
                Some((enum_name, Some(output)))
            }
            RuleConfigElement::Object(hash_map) => {
                let struct_name = if self.seen_names.contains(&field_name.to_case(Case::Pascal)) {
                    let mut iteration = 0;
                    loop {
                        let struct_name =
                            format!("{}{iteration}", field_name.to_case(Case::Pascal));
                        if !self.seen_names.contains(&struct_name) {
                            break struct_name;
                        }
                        iteration += 1;
                    }
                } else {
                    field_name.to_case(Case::Pascal)
                };
                self.seen_names.insert(struct_name.clone());
                let mut output = String::from(
                    "#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]\n",
                );
                output.push_str("#[schemars(rename_all = \"camelCase\")]\n");
                let _ = writeln!(output, "struct {struct_name} {{");
                let mut fields_output = String::new();
                for (raw_key, value) in hash_map {
                    let key = &raw_key.to_case(Case::Pascal);
                    let Some((value_label, value_output)) = self.extract_output_inner(value, key)
                    else {
                        continue;
                    };
                    if key.to_case(Case::Camel) != *raw_key {
                        let _ = writeln!(output, "    #[serde(rename = \"{raw_key}\")]");
                    }
                    let _ = writeln!(output, "    {}: {value_label},", key.to_case(Case::Snake));
                    if let Some(value_output) = value_output {
                        let _ = writeln!(fields_output, "{value_output}\n");
                    }
                }
                let _ = writeln!(output, "}}\n{fields_output}");
                Some((struct_name, Some(output)))
            }
            RuleConfigElement::Array(element) => {
                let (element_label, element_output) =
                    self.extract_output_inner(element, field_name)?;
                Some((format!("Vec<{element_label}>"), element_output))
            }
            RuleConfigElement::Set(element) => {
                self.has_hash_set = true;
                let (element_label, element_output) =
                    self.extract_output_inner(element, field_name)?;
                Some((format!("FxHashSet<{element_label}>"), element_output))
            }
            RuleConfigElement::Integer => Some((String::from("i32"), None)),
            RuleConfigElement::String => Some((String::from("String"), None)),
            RuleConfigElement::Number => Some((String::from("f32"), None)),
            RuleConfigElement::Boolean => Some((String::from("bool"), None)),
            RuleConfigElement::Nullable(element) => {
                let (element_label, element_output) =
                    self.extract_output_inner(element, field_name)?;
                Some((format!("Option<{element_label}>"), element_output))
            }
            RuleConfigElement::Map(element) => {
                let (element_label, element_output) =
                    self.extract_output_inner(element, field_name)?;
                self.has_hash_map = true;
                Some((format!("FxHashMap<String, {element_label}>"), element_output))
            }
            RuleConfigElement::StringLiteral(_)
            | RuleConfigElement::True
            | RuleConfigElement::False
            | RuleConfigElement::Null => {
                self.log_error(&format!("Unhandled element for output: {element:?}"));
                None
            }
        }
    }
}

struct RuleConfig<'a> {
    elements: Vec<RuleConfigElement>,
    next_element: Option<RuleConfigElement>,
    source_text: &'a str,
    has_errors: bool,
    log_errors: bool,
}

impl<'a> RuleConfig<'a> {
    fn new(source_text: &'a str, log_errors: bool) -> Self {
        Self { elements: vec![], next_element: None, source_text, has_errors: false, log_errors }
    }

    fn log_error(&mut self, message: &str) {
        if self.log_errors {
            println!("\x1b[31m[ERROR]\x1b[0m: {message}");
        }
        self.has_errors = true;
    }

    // Helper function to handle 'type' property
    fn handle_type_property(&mut self, value: &Expression<'a>) -> Option<RuleConfigElement> {
        match value {
            Expression::StringLiteral(lit) => self.parse_type_string_literal(lit),
            Expression::ArrayExpression(array_expression) => {
                self.parse_type_array_expression(array_expression)
            }
            _ => {
                self.log_error(&format!(
                    "Unhandled `type` expression: {}",
                    value.span().source_text(self.source_text)
                ));
                None
            }
        }
    }

    // Helper function to parse type string literals
    fn parse_type_string_literal(&mut self, lit: &StringLiteral) -> Option<RuleConfigElement> {
        match lit.value.as_str() {
            "string" => Some(RuleConfigElement::String),
            "boolean" => Some(RuleConfigElement::Boolean),
            "number" => Some(RuleConfigElement::Number),
            "integer" => Some(RuleConfigElement::Integer),
            "array" | "object" => None,
            _ => {
                self.log_error(&format!("Unhandled `type` value: {}", lit.value));
                None
            }
        }
    }

    // Helper function to parse type array expressions
    fn parse_type_array_expression(
        &mut self,
        array_expression: &ArrayExpression<'a>,
    ) -> Option<RuleConfigElement> {
        if array_expression.elements.len() != 2 {
            if array_expression.elements.len() != 1 {
                self.log_error(&format!(
                    "Unhandled `type` expression: {}",
                    array_expression.span().source_text(self.source_text)
                ));
                return None;
            }
            let ArrayExpressionElement::StringLiteral(literal) = &array_expression.elements[0]
            else {
                self.log_error(&format!(
                    "Unhandled `type` expression: {}",
                    array_expression.span().source_text(self.source_text)
                ));
                return None;
            };
            let element = self.parse_type_string_literal(literal)?;
            return Some(RuleConfigElement::Nullable(Box::new(element)));
        }
        let first_element = &array_expression.elements[0];
        let second_element = &array_expression.elements[1];
        let ArrayExpressionElement::StringLiteral(first_literal) = first_element else {
            self.log_error(&format!(
                "Unhandled `type` expression: {}",
                array_expression.span().source_text(self.source_text)
            ));
            return None;
        };
        let ArrayExpressionElement::StringLiteral(second_literal) = second_element else {
            self.log_error(&format!(
                "Unhandled `type` expression: {}",
                array_expression.span().source_text(self.source_text)
            ));
            return None;
        };
        if (first_literal.value == "null") == (second_literal.value == "null") {
            self.log_error(&format!(
                "Unhandled `type` expression: {}",
                array_expression.span().source_text(self.source_text)
            ));
            return None;
        }
        let non_null_literal =
            if first_literal.value == "null" { second_literal } else { first_literal };
        let nested_element = self.parse_type_string_literal(non_null_literal)?;
        Some(RuleConfigElement::Nullable(Box::new(nested_element)))
    }

    // Helper function to extract properties
    fn extract_properties(
        &mut self,
        object_expression: &ObjectExpression<'a>,
    ) -> FxHashMap<String, RuleConfigElement> {
        let mut properties: FxHashMap<String, RuleConfigElement> = FxHashMap::default();
        for object_property_kind in &object_expression.properties {
            let ObjectPropertyKind::ObjectProperty(object_property) = &object_property_kind else {
                self.log_error(&format!(
                    "Cannot parse object property kind: {}",
                    object_property_kind.span().source_text(self.source_text)
                ));
                continue;
            };
            let PropertyKey::StaticIdentifier(identifier) = &object_property.key else {
                self.log_error(&format!(
                    "Cannot parse object property key: {}",
                    object_property.key.span().source_text(self.source_text)
                ));
                continue;
            };
            let Expression::ObjectExpression(object_expression) = &object_property.value else {
                self.log_error(&format!(
                    "Cannot parse object property value: {}",
                    object_property.value.span().source_text(self.source_text)
                ));
                continue;
            };
            self.visit_object_expression(object_expression);
            let Some(element) = self.next_element.take() else {
                self.log_error(&String::from("Cannot find next element"));
                continue;
            };
            properties.insert(identifier.name.into(), element);
        }
        properties
    }

    // Helper function to extract enum elements
    fn extract_enum_elements(
        &mut self,
        array_expression: &ArrayExpression<'a>,
    ) -> Vec<RuleConfigElement> {
        array_expression
            .elements
            .iter()
            .filter_map(|arg| match arg {
                ArrayExpressionElement::StringLiteral(string_literal) => {
                    Some(RuleConfigElement::StringLiteral(string_literal.value.into()))
                }
                ArrayExpressionElement::BooleanLiteral(boolean_literal) => {
                    if boolean_literal.value {
                        Some(RuleConfigElement::True)
                    } else {
                        Some(RuleConfigElement::False)
                    }
                }
                ArrayExpressionElement::NullLiteral(_) => Some(RuleConfigElement::Null),
                _ => {
                    self.log_error(&format!(
                        "Cannot parse `enum` value: {}",
                        arg.span().source_text(self.source_text)
                    ));
                    None
                }
            })
            .collect::<Vec<_>>()
    }

    // Helper function to extract 'anyOf' or 'oneOf' elements
    fn extract_any_of_elements(
        &mut self,
        array_expression: &ArrayExpression<'a>,
        identifier: &IdentifierName,
    ) -> Vec<RuleConfigElement> {
        let mut elements = Vec::new();
        for arg in &array_expression.elements {
            let ArrayExpressionElement::ObjectExpression(object_expression) = arg else {
                self.log_error(&format!(
                    "Cannot parse `{}` value: {}",
                    identifier.name,
                    arg.span().source_text(self.source_text)
                ));
                continue;
            };
            self.visit_object_expression(object_expression);
            let Some(element) = self.next_element.take() else {
                return elements;
            };
            match element {
                RuleConfigElement::Enum(child_elements) => {
                    elements.extend(child_elements);
                }
                _ => {
                    elements.push(element);
                }
            }
        }
        elements
    }
}

impl<'a> Visit<'a> for RuleConfig<'a> {
    fn visit_program(&mut self, program: &Program<'a>) {
        for stmt in &program.body {
            self.visit_statement(stmt);
        }
    }

    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        let Statement::ExpressionStatement(expression_statement) = stmt else {
            return;
        };
        let Expression::AssignmentExpression(assignment_expression) =
            &expression_statement.expression
        else {
            return;
        };
        let AssignmentTarget::StaticMemberExpression(static_member_expression) =
            &assignment_expression.left
        else {
            return;
        };
        let Expression::Identifier(identifier) = &static_member_expression.object else {
            return;
        };
        if identifier.name != "module" {
            return;
        }
        if static_member_expression.property.name != "exports" {
            return;
        }
        let Expression::ObjectExpression(object_expression) = &assignment_expression.right else {
            return;
        };
        for object_property_kind in &object_expression.properties {
            let ObjectPropertyKind::ObjectProperty(object_property) = &object_property_kind else {
                continue;
            };
            let PropertyKey::StaticIdentifier(identifier) = &object_property.key else {
                continue;
            };
            if identifier.name != "meta" {
                continue;
            }
            let Expression::ObjectExpression(object_expression) = &object_property.value else {
                continue;
            };
            for object_property_kind in &object_expression.properties {
                let ObjectPropertyKind::ObjectProperty(object_property) = &object_property_kind
                else {
                    continue;
                };
                let PropertyKey::StaticIdentifier(identifier) = &object_property.key else {
                    continue;
                };
                if identifier.name != "schema" {
                    continue;
                }
                match &object_property.value {
                    Expression::ArrayExpression(array_expression) => {
                        self.elements = array_expression
                            .elements
                            .iter()
                            .filter_map(|element| {
                                let ArrayExpressionElement::ObjectExpression(object_expression) =
                                    element
                                else {
                                    return None;
                                };
                                self.next_element = None;
                                self.visit_object_expression(object_expression);
                                self.next_element.take()
                            })
                            .collect::<Vec<_>>();
                    }
                    Expression::ObjectExpression(object_expression) => {
                        self.visit_object_expression(object_expression);
                        let Some(element) = self.next_element.take() else {
                            return;
                        };
                        self.elements = vec![element];
                    }
                    _ => {
                        self.log_error(&format!(
                            "Cannot parse `schema` value: {}",
                            object_property.value.span().source_text(self.source_text)
                        ));
                    }
                }
                return;
            }
        }
    }

    fn visit_object_expression(&mut self, object_expression: &ObjectExpression<'a>) {
        let mut rule_config_element = None;
        let mut is_unique = false;
        for object_property_kind in &object_expression.properties {
            let ObjectPropertyKind::ObjectProperty(object_property) = &object_property_kind else {
                self.log_error(&format!(
                    "Cannot parse object property kind: {}",
                    object_property_kind.span().source_text(self.source_text)
                ));
                continue;
            };
            let PropertyKey::StaticIdentifier(identifier) = &object_property.key else {
                self.log_error(&format!(
                    "Cannot parse object property key: {}",
                    object_property.key.span().source_text(self.source_text)
                ));
                continue;
            };
            match identifier.name.as_str() {
                "type" => {
                    rule_config_element = self.handle_type_property(&object_property.value);
                }
                "properties" => {
                    let Expression::ObjectExpression(object_expression) = &object_property.value
                    else {
                        self.log_error(&format!(
                            "Cannot parse `properties` value: {}",
                            object_property.value.span().source_text(self.source_text)
                        ));
                        continue;
                    };
                    let properties = self.extract_properties(object_expression);
                    rule_config_element = Some(RuleConfigElement::Object(properties));
                }
                "items" => {
                    let Expression::ObjectExpression(object_expression) = &object_property.value
                    else {
                        self.log_error(&format!(
                            "Cannot parse `items` value: {}",
                            object_property.value.span().source_text(self.source_text)
                        ));
                        continue;
                    };
                    self.visit_object_expression(object_expression);
                    let Some(element) = self.next_element.take() else {
                        self.log_error(&String::from("Cannot find next element"));
                        continue;
                    };
                    if is_unique {
                        rule_config_element = Some(RuleConfigElement::Set(Box::new(element)));
                    } else {
                        rule_config_element = Some(RuleConfigElement::Array(Box::new(element)));
                    }
                }
                "uniqueItems" => {
                    let Expression::BooleanLiteral(boolean_literal) = &object_property.value else {
                        self.log_error(&format!(
                            "Cannot parse `uniqueItems` value: {}",
                            object_property.value.span().source_text(self.source_text)
                        ));
                        continue;
                    };
                    if !boolean_literal.value {
                        continue;
                    }
                    is_unique = true;
                    let Some(RuleConfigElement::Array(element)) = rule_config_element else {
                        continue;
                    };
                    rule_config_element = Some(RuleConfigElement::Set(element));
                }
                "enum" => {
                    let Expression::ArrayExpression(array_expression) = &object_property.value
                    else {
                        self.log_error(&format!(
                            "Cannot parse `enum` values: {}",
                            object_property.value.span().source_text(self.source_text)
                        ));
                        continue;
                    };
                    let elements = self.extract_enum_elements(array_expression);
                    rule_config_element = Some(RuleConfigElement::Enum(elements));
                }
                "anyOf" | "oneOf" => {
                    let Expression::ArrayExpression(array_expression) = &object_property.value
                    else {
                        self.log_error(&format!(
                            "Cannot parse `{}` value: {}",
                            identifier.name,
                            object_property.value.span().source_text(self.source_text)
                        ));
                        continue;
                    };
                    let elements = self.extract_any_of_elements(array_expression, identifier);
                    rule_config_element = Some(RuleConfigElement::Enum(elements));
                }
                "additionalProperties" => match &object_property.value {
                    Expression::ObjectExpression(object_expression) => {
                        self.visit_object_expression(object_expression);
                        let Some(element) = self.next_element.take() else {
                            self.log_error(&String::from("Cannot find next element"));
                            continue;
                        };
                        rule_config_element = Some(RuleConfigElement::Map(Box::new(element)));
                    }
                    Expression::BooleanLiteral(boolean_literal) => {
                        if boolean_literal.value {
                            self.log_error(&format!(
                                "Unhandled `additionalProperties` value: {}",
                                object_property.value.span().source_text(self.source_text)
                            ));
                        }
                    }
                    _ => {
                        self.log_error(&format!(
                            "Unhandled `additionalProperties` value: {}",
                            object_property.value.span().source_text(self.source_text)
                        ));
                    }
                },
                "default" | "required" | "minItems" | "minimum" | "minLength" | "maxItems"
                | "minProperties" | "maximum" | "pattern" => {}
                _ => {
                    self.log_error(&format!("Unhandled key `{}`", identifier.name));
                }
            }
        }
        self.next_element = rule_config_element;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    ESLint,
    Jest,
    Typescript,
    Unicorn,
    Import,
    React,
    ReactPerf,
    JSXA11y,
    Oxc,
    NextJS,
    JSDoc,
    Node,
    Promise,
    Vitest,
    Regexp,
    Vue,
}

impl TryFrom<&str> for RuleKind {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "eslint" => Ok(Self::ESLint),
            "jest" => Ok(Self::Jest),
            "typescript" => Ok(Self::Typescript),
            "unicorn" => Ok(Self::Unicorn),
            "import" => Ok(Self::Import),
            "react" => Ok(Self::React),
            "react-perf" => Ok(Self::ReactPerf),
            "jsx-a11y" => Ok(Self::JSXA11y),
            "oxc" => Ok(Self::Oxc),
            "nextjs" => Ok(Self::NextJS),
            "jsdoc" => Ok(Self::JSDoc),
            "n" => Ok(Self::Node),
            "promise" => Ok(Self::Promise),
            "vitest" => Ok(Self::Vitest),
            "regexp" => Ok(Self::Regexp),
            "vue" => Ok(Self::Vue),
            _ => Err(format!("Invalid `RuleKind`, got `{value}`")),
        }
    }
}

impl Display for RuleKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let kind_name = match self {
            Self::ESLint => "eslint",
            Self::Typescript => "typescript-eslint",
            Self::Jest => "eslint-plugin-jest",
            Self::Unicorn => "eslint-plugin-unicorn",
            Self::Import => "eslint-plugin-import",
            Self::React => "eslint-plugin-react",
            Self::ReactPerf => "eslint-plugin-react-perf",
            Self::JSXA11y => "eslint-plugin-jsx-a11y",
            Self::Oxc => "oxc",
            Self::NextJS => "eslint-plugin-next",
            Self::JSDoc => "eslint-plugin-jsdoc",
            Self::Node => "eslint-plugin-n",
            Self::Promise => "eslint-plugin-promise",
            Self::Vitest => "eslint-plugin-vitest",
            Self::Regexp => "eslint-plugin-regexp",
            Self::Vue => "eslint-plugin-vue",
        };
        f.write_str(kind_name)
    }
}

/// Generate upstream test URL for a given rule kind and name
fn get_upstream_test_url(rule_kind: RuleKind, rule_name: &str) -> String {
    let kebab_name = rule_name.to_case(Case::Kebab);
    let camel_name = rule_name.to_case(Case::Camel);

    match rule_kind {
        RuleKind::ESLint => format!("{ESLINT_TEST_PATH}/{kebab_name}.js"),
        RuleKind::Jest => format!("{JEST_TEST_PATH}/{kebab_name}.test.ts"),
        RuleKind::Typescript => format!("{TYPESCRIPT_ESLINT_TEST_PATH}/{kebab_name}.test.ts"),
        RuleKind::Unicorn => format!("{UNICORN_TEST_PATH}/{kebab_name}.js"),
        RuleKind::Import => format!("{IMPORT_TEST_PATH}/{kebab_name}.js"),
        RuleKind::React => format!("{REACT_TEST_PATH}/{kebab_name}.js"),
        RuleKind::ReactPerf => format!("{REACT_PERF_TEST_PATH}/{kebab_name}.js"),
        RuleKind::JSXA11y => format!("{JSX_A11Y_TEST_PATH}/{kebab_name}-test.js"),
        RuleKind::NextJS => format!("{NEXT_JS_TEST_PATH}/{kebab_name}.test.ts"),
        RuleKind::JSDoc => format!("{JSDOC_TEST_PATH}/{camel_name}.js"),
        RuleKind::Node => format!("{NODE_TEST_PATH}/{kebab_name}.js"),
        RuleKind::Promise => format!("{PROMISE_TEST_PATH}/{kebab_name}.js"),
        RuleKind::Vitest => format!("{VITEST_TEST_PATH}/{kebab_name}.test.ts"),
        RuleKind::Regexp => format!("{REGEXP_TEST_PATH}/{kebab_name}.ts"),
        RuleKind::Vue => format!("{VUE_TEST_PATH}/{kebab_name}.js"),
        RuleKind::Oxc => String::new(),
    }
}

/// Detect pattern type from source code
fn detect_pattern_type(source: &str) -> &'static str {
    if source.contains(".map(") {
        "Array.map() with template literal"
    } else if source.contains(".flatMap(") {
        "Array.flatMap() operation"
    } else if source.contains(".filter(") {
        "Array.filter() operation"
    } else if source.contains("...") {
        "SpreadElement"
    } else if source.contains("(") && !source.starts_with('[') {
        "Runtime function call"
    } else {
        "Complex expression"
    }
}

/// Generate enhanced FIXME comment with upstream URL and pattern info
fn extract_helper_declarations(full_source: &str, snippet: &str) -> String {
    use std::collections::HashSet;

    // Find candidate identifiers from the snippet
    let ident_re = regex!(r"\b([A-Za-z_]\w+)\b");
    let mut idents = HashSet::new();
    for cap in ident_re.captures_iter(snippet) {
        let id = &cap[1];
        // skip common words
        if ["test", "describe", "it", "code", "filename", "options", "errors", "map", "filter", "join"].contains(&id) {
            continue;
        }
        if id.len() > 1 {
            idents.insert(id.to_string());
        }
    }

    if idents.is_empty() {
        return String::new();
    }

    let mut helpers = String::new();
    let lines: Vec<&str> = full_source.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        // simple declaration patterns
        if let Some(cap) = regex!(r"^(?:const|let|var)\s+([A-Za-z_]\w+)").captures(line) {
            let name = &cap[1];
            if idents.contains(name) {
                // include a small window around the declaration for context
                let start = if i >= 3 { i - 3 } else { 0 };
                let end = (i + 6).min(lines.len());
                helpers.push_str("/* Helper: ");
                helpers.push_str(name);
                helpers.push_str(" */\n");
                for j in start..end {
                    helpers.push_str(lines[j]);
                    helpers.push_str("\n");
                }
                helpers.push_str("\n");
            }
        }
        if let Some(cap) = regex!(r"^function\s+([A-Za-z_]\w+)").captures(line) {
            let name = &cap[1];
            if idents.contains(name) {
                // include full function by scanning until balanced braces
                let mut depth = 0isize;
                let mut j = i;
                while j < lines.len() {
                    if lines[j].contains('{') { depth += lines[j].matches('{').count() as isize; }
                    if lines[j].contains('}') { depth -= lines[j].matches('}').count() as isize; }
                    helpers.push_str(lines[j]); helpers.push_str("\n");
                    j += 1;
                    if depth <= 0 { break; }
                }
                helpers.push_str("\n");
            }
        }
    }

    helpers
}

fn generate_enhanced_fixme(
    reason: &str,
    snippet: &str,
    rule_kind: RuleKind,
    rule_name: &str,
    full_source: &str,
) -> String {
    let pattern = detect_pattern_type(snippet);
    let upstream_url = get_upstream_test_url(rule_kind, rule_name);
    let truncated = if snippet.len() > 200 { format!("{}...", &snippet[..200]) } else { snippet.to_string() };

    let helpers = extract_helper_declarations(full_source, snippet);

    let mut result = format!(
        "// FIXME: {reason}\n\
         // Pattern: {pattern}\n\
         // Original source:\n\
         //   {truncated}\n\
         //\n\
         // Upstream tests: {upstream_url}\n\
         //\n",
        reason = reason,
        pattern = pattern,
        truncated = truncated.replace('\n', "\n         //   "),
        upstream_url = upstream_url
    );

    if !helpers.is_empty() {
        result.push_str("// Helper declarations from original test file:\n");
        for line in helpers.lines() {
            result.push_str("// ");
            result.push_str(line);
            result.push_str("\n");
        }
    }

    result.push_str("// TODO: Manually expand these tests or improve generator to handle this pattern");
    result
}

/// Check if a plugin uses snapshot-based test generation (Tier 1)
fn uses_snapshot_tests(rule_kind: RuleKind) -> bool {
    matches!(rule_kind, RuleKind::Unicorn | RuleKind::Regexp)
}

/// Check if a plugin uses Jest/Vitest snapshots (Tier 2)
fn uses_jest_snapshots(rule_kind: RuleKind) -> bool {
    matches!(
        rule_kind,
        RuleKind::Jest
            | RuleKind::Vitest
            | RuleKind::ReactPerf // react-hooks is not in RuleKind yet? User guide mentioned it.
            | RuleKind::Promise // Add others as needed based on the guide
    )
}

/// Check if a plugin uses MD docs (Tier 3)
fn uses_md_docs(rule_kind: RuleKind) -> bool {
    matches!(
        rule_kind,
        RuleKind::ESLint
            | RuleKind::React
            | RuleKind::Import
            | RuleKind::JSXA11y
            | RuleKind::JSDoc
            | RuleKind::Node // Add others from the guide (e.g. typescript-eslint if we support it)
    )
}

/// Generate test context from snapshot files for configured plugins
/// This is the primary test generation method for unicorn and regexp plugins
fn snapshot_codegen(rule_kind: RuleKind, kebab_rule_name: &str) -> Context {
    use rulegen::snapshot::parse_snapshot_file;

    // Get snapshot URL based on plugin configuration
    let snapshot_url = match rule_kind {
        RuleKind::Unicorn => format!("{}/{}.js.md", UNICORN_SNAPSHOT_PATH, kebab_rule_name),
        RuleKind::Regexp => format!("{}/{}.ts.md", REGEXP_SNAPSHOT_PATH, kebab_rule_name),
        _ => panic!("snapshot_codegen called for non-snapshot plugin"),
    };

    println!("📸 Attempting snapshot codegen from: {}", snapshot_url);

    // Download snapshot
    let content = oxc_tasks_common::agent()
        .get(&snapshot_url)
        .call()
        .and_then(|mut res| res.body_mut().read_to_string())
        .expect("Failed to download snapshot");

    println!("   ✅ Downloaded {} bytes", content.len());

    // Parse snapshot
    let test_cases = parse_snapshot_file(&content);

    if test_cases.is_empty() {
        panic!("No test cases found in snapshot for {}", kebab_rule_name);
    }

    println!("   ✅ Parsed {} test cases from snapshot!", test_cases.len());

    // Convert to pass/fail/fix case strings
    let mut pass_cases = Vec::new();
    let mut fail_cases = Vec::new();
    let mut fix_cases = Vec::new();
    let mut any_filename = false;

    for test in test_cases {
        let (mut code, config, output, mut filename) = test.to_test_parts();

        // If filename wasn't provided by the snapshot parser, but the input code
        // contains a `/* Filename ... */` comment, extract it and clear the code
        // so generated tuples match ("", None, None, Some(PathBuf::from(...))).
        if filename.is_none() {
            use lazy_regex::regex;
            let re = regex!(r"/\*\s*Filename:?\s*(.+?)\s*\*/");
            if let Some(cap) = re.captures(&code) {
                filename = Some(cap[1].trim().to_string());
                code = String::new();
            }
        }

        if filename.is_some() {
            // record presence of filename for Context
            any_filename = true;
        }

        // Format code for Rust
        let code_str = format_code_snippet(&code);
        let config_str = config
            .as_ref()
            .map_or("None".to_string(), |c| format!("Some(serde_json::json!({}))", c));

        if test.is_invalid() {
            // Fail case — include filename if present as Some(PathBuf::from("..."))
            if let Some(fname) = filename.as_ref() {
                let fname_literal = format!("Some(PathBuf::from(\"{}\"))", fname);
                fail_cases.push(format!("({}, {}, {})", code_str, config_str, fname_literal));
            } else {
                fail_cases.push(format!("({}, {}, None)", code_str, config_str));
            }

            // Fix case if output exists
            if output.is_some() {
                let output_str = format_code_snippet(output.as_ref().unwrap());
                if let Some(fname) = filename.as_ref() {
                    let fname_literal = format!("Some(PathBuf::from(\"{}\"))", fname);
                    fix_cases.push(format!(
                        "({}, {}, {}, {})",
                        code_str, output_str, config_str, fname_literal
                    ));
                } else {
                    fix_cases.push(format!("({}, {}, {})", code_str, output_str, config_str));
                }
            }
        } else {
            // Pass case
            if let Some(fname) = filename.as_ref() {
                let fname_literal = format!("Some(PathBuf::from(\"{}\"))", fname);
                pass_cases.push(format!("({}, {}, {})", code_str, config_str, fname_literal));
            } else {
                pass_cases.push(format!("({}, {}, None)", code_str, config_str));
            }
        }
    }

    println!(
        "   📊 Generated: {} pass, {} fail, {} fix cases",
        pass_cases.len(),
        fail_cases.len(),
        fix_cases.len()
    );

    let rule_name = kebab_rule_name.replace('-', "_");
    let mut ctx =
        Context::new(rule_kind, &rule_name, pass_cases.join(",\n\t\t"), fail_cases.join(",\n\t\t"));

    if any_filename {
        ctx = ctx.with_filename(true);
    }

    if !fix_cases.is_empty() {
        ctx = ctx.with_fix_cases(fix_cases.join(",\n\t\t"));
    }

    ctx
}

/// Generate test context from MD documentation files
/// This is Tier 2 - for plugins with eslint-doc-generator
fn md_docs_codegen(rule_kind: RuleKind, kebab_rule_name: &str) -> Option<Context> {
    use rulegen::md_docs::{MDDocTest, md_docs_codegen as parse_md_docs};

    // Get docs URL based on plugin
    let docs_url = match rule_kind {
        RuleKind::ESLint => format!("{}/{}.md", ESLINT_DOCS_PATH, kebab_rule_name),
        RuleKind::React => format!("{}/{}.md", REACT_DOCS_PATH, kebab_rule_name),
        RuleKind::Import => format!("{}/{}.md", IMPORT_DOCS_PATH, kebab_rule_name),
        RuleKind::JSXA11y => format!("{}/{}.md", JSX_A11Y_DOCS_PATH, kebab_rule_name),
        RuleKind::JSDoc => format!("{}/{}.md", JSDOC_DOCS_PATH, kebab_rule_name),
        RuleKind::Node => format!("{}/{}.md", N_DOCS_PATH, kebab_rule_name),
        _ => return None,
    };

    let plugin_name = match rule_kind {
        RuleKind::ESLint => "eslint",
        RuleKind::React => "eslint-plugin-react",
        RuleKind::Import => "eslint-plugin-import",
        RuleKind::JSXA11y => "eslint-plugin-jsx-a11y",
        RuleKind::JSDoc => "eslint-plugin-jsdoc",
        RuleKind::Node => "eslint-plugin-n",
        _ => return None,
    };

    println!("📄 Attempting MD docs codegen from: {}", docs_url);

    // Parse MD docs
    let test_cases: Vec<MDDocTest> = parse_md_docs(plugin_name, kebab_rule_name, &docs_url);

    if test_cases.is_empty() {
        println!("   ⚠️  No test cases found in MD docs");
        return None;
    }

    println!("   ✅ Parsed {} test cases from MD docs!", test_cases.len());

    // Convert to pass/fail case strings
    let mut pass_cases = Vec::new();
    let mut fail_cases = Vec::new();

    for test in test_cases {
        let code_str = format_code_snippet(&test.code);
        let config_str = test
            .config
            .as_ref()
            .map_or_else(|| "None".to_string(), |c| format!("Some(serde_json::json!({}))", c));

        if test.is_invalid {
            fail_cases.push(format!("({}, {}, None)", code_str, config_str));
        } else {
            pass_cases.push(format!("({}, {}, None)", code_str, config_str));
        }
    }

    println!(
        "   📊 Generated: {} pass, {} fail cases from MD docs",
        pass_cases.len(),
        fail_cases.len()
    );

    let rule_name = kebab_rule_name.replace('-', "_");
    Some(Context::new(
        rule_kind,
        &rule_name,
        pass_cases.join(",\n\t\t"),
        fail_cases.join(",\n\t\t"),
    ))
}

/// Generate test context from Jest/Vitest snapshots (Tier 2)
fn jest_snapshot_codegen(rule_kind: RuleKind, kebab_rule_name: &str) -> Option<Context> {
    use rulegen::jest_snapshot::{TestCase, jest_snapshot_codegen as parse_jest_snapshots};

    // We need to know the repo info to construct the URL
    // This is a bit hacky, but we can map RuleKind to owner/repo
    let (owner, repo) = match rule_kind {
        RuleKind::Jest => ("jest-community", "eslint-plugin-jest"),
        RuleKind::Vitest => ("veritem", "eslint-plugin-vitest"),
        RuleKind::Promise => ("xjamundx", "eslint-plugin-promise"),
        // Add others
        _ => return None,
    };

    println!("📸 Attempting Jest snapshot codegen for {}/{}", owner, repo);

    let test_cases = parse_jest_snapshots(owner, repo, kebab_rule_name);

    if test_cases.is_empty() {
        println!("   ⚠️  No test cases found in Jest snapshots");
        return None;
    }

    println!("   ✅ Parsed {} test cases from Jest snapshots!", test_cases.len());

    // Convert to pass/fail case strings
    let mut pass_cases = Vec::new();
    let mut fail_cases = Vec::new();

    for test in test_cases {
        let code_str = format_code_snippet(&test.code);
        let config_str = test
            .config
            .as_ref()
            .map_or_else(|| "None".to_string(), |c| format!("Some(serde_json::json!({}))", c));

        if test.is_invalid {
            fail_cases.push(format!("({}, {}, None)", code_str, config_str));
        } else {
            pass_cases.push(format!("({}, {}, None)", code_str, config_str));
        }
    }

    println!(
        "   📊 Generated: {} pass, {} fail cases from Jest snapshots",
        pass_cases.len(),
        fail_cases.len()
    );

    let rule_name = kebab_rule_name.replace('-', "_");
    Some(Context::new(
        rule_kind,
        &rule_name,
        pass_cases.join(",\n\t\t"),
        fail_cases.join(",\n\t\t"),
    ))
}

/// Generate test context from JS test files using sandboxed execution
/// This is the legacy/default path for most plugins
fn js_codegen(
    rule_kind: RuleKind,
    rule_name: &str,
    rule_test_path: &str,
    rule_src_path: &str,
    language: &'static str,
) -> Context {
    println!("📝 Falling back to JS-based test generation");
    println!("Reading test file from {rule_test_path}");

    let test_body = oxc_tasks_common::agent()
        .get(rule_test_path)
        .call()
        .map(|mut res| res.body_mut().read_to_string());

    let mut context = match test_body {
        Ok(Ok(body)) => {
            let allocator = Allocator::default();
            let source_type = SourceType::from_path(rule_test_path).unwrap();
            let ret = Parser::new(&allocator, &body, source_type).parse();
            assert!(ret.errors.is_empty());

            let mut state = State::new(&body, &allocator);
            state.visit_program(&ret.program);

            let pass_cases = state.pass_cases();
            let fail_cases = state.fail_cases();
            println!(
                "File parsed and {} pass cases, {} fail cases are found",
                pass_cases.len(),
                fail_cases.len()
            );

            let pass_has_config = pass_cases.iter().any(|case| case.config.is_some());
            let fail_has_config = fail_cases.iter().any(|case| case.config.is_some());
            let has_config = pass_has_config || fail_has_config;

            let pass_has_settings = pass_cases.iter().any(|case| case.settings.is_some());
            let fail_has_settings = fail_cases.iter().any(|case| case.settings.is_some());
            let has_settings = pass_has_settings || fail_has_settings;

            let pass_has_filename = pass_cases.iter().any(|case| case.filename.is_some());
            let fail_has_filename = fail_cases.iter().any(|case| case.filename.is_some());
            let has_filename = pass_has_filename || fail_has_filename;

            let gen_cases_string = |cases: Vec<TestCase>| {
                let mut codes = vec![];
                let mut fix_codes = vec![];
                let mut last_comment = String::new();
                for case in cases {
                    let current_comment = case.group_comment();
                    let mut code = case.code(has_config, has_settings, has_filename);
                    if code.is_empty() {
                        continue;
                    }
                    if let Some(current_comment) = current_comment
                        && current_comment != last_comment
                    {
                        last_comment = current_comment.to_string();
                        code = format!(
                            "// {}\n{}",
                            &last_comment,
                            case.code(has_config, has_settings, has_filename)
                        );
                    }

                    if let Some(output) = case.output() {
                        fix_codes.push(output);
                    }

                    codes.push(code);
                }

                (codes.join(",\n"), fix_codes.join(",\n"))
            };

            let (pass_cases, _) = gen_cases_string(pass_cases);
            let (fail_cases, fix_cases) = gen_cases_string(fail_cases);

            // Format skipped tests as FIXME comments
            let format_skipped_tests = |skipped: &[(String, String)]| {
                if skipped.is_empty() {
                    String::new()
                } else {
                    let mut result = String::new();
                    for (reason, source) in skipped {
                        let fixme = generate_enhanced_fixme(reason, source, rule_kind, rule_name, &body);
                        result.push_str(&fixme);
                        result.push_str("\n");
                    }
                    result
                }
            };

            let skipped_valid = format_skipped_tests(&state.skipped_valid_tests);
            let skipped_invalid = format_skipped_tests(&state.skipped_invalid_tests);

            let pass_cases = if !skipped_valid.is_empty() {
                if pass_cases.is_empty() {
                    skipped_valid.trim_end().to_string()
                } else {
                    format!("{},\n{}", pass_cases, skipped_valid.trim_end())
                }
            } else {
                pass_cases
            };

            let fail_cases = if !skipped_invalid.is_empty() {
                if fail_cases.is_empty() {
                    skipped_invalid.trim_end().to_string()
                } else {
                    format!("{},\n{}", fail_cases, skipped_invalid.trim_end())
                }
            } else {
                fail_cases
            };

            Context::new(rule_kind, rule_name, pass_cases, fail_cases)
                .with_language(language)
                .with_filename(has_filename)
                .with_fix_cases(fix_cases)
        }
        Err(err) => {
            println!("Rule tests {rule_name} cannot be found in {rule_kind}, use empty template.");
            println!("Error: {err}");
            Context::new(rule_kind, rule_name, String::new(), String::new())
        }
        Ok(Err(err)) => {
            println!("Failed to convert rule test code to string: {err}, use empty template");
            Context::new(rule_kind, rule_name, String::new(), String::new())
        }
    };

    println!("Reading rule source file from {rule_src_path}");

    let rule_src_body = oxc_tasks_common::agent()
        .get(rule_src_path)
        .call()
        .map(|mut res| res.body_mut().read_to_string());
    match rule_src_body {
        Ok(Ok(body)) => {
            let allocator = Allocator::default();
            let source_type = SourceType::from_path(rule_src_path).unwrap();
            let ret = Parser::new(&allocator, &body, source_type).parse();
            assert!(ret.errors.is_empty());
            let debug_mode = false;
            let mut config = RuleConfig::new(&body, debug_mode);
            // TODO: Use the tasks/lint_rules package to get the runtime config object from javascript
            // and parse it here to resolve values of expressions.
            config.visit_program(&ret.program);
            if debug_mode {
                println!("Rule config: {:?}", config.elements);
            }
            let mut rule_config_output = RuleConfigOutput::new(debug_mode);
            let config_names = config
                .elements
                .iter()
                .enumerate()
                .filter_map(|(index, element)| {
                    let element_name = format!("ConfigElement{index}");
                    rule_config_output.extract_output(element, element_name.as_str())
                })
                .collect::<Vec<_>>();
            if debug_mode {
                println!("Rule config names: {config_names:?}");
                println!("Rule Output:\n{}", rule_config_output.output);
            }
            if rule_config_output.has_errors {
                println!("Rule config parsed, but with fatal errors. Not writing config.");
            } else if config.has_errors {
                println!("Rule config parsed, but with errors.");
            } else {
                println!("Rule config parsed.");
            }
            if !config_names.is_empty() && !rule_config_output.has_errors {
                let rule_config_tuple = format!("({})", config_names.join(", "));
                context = context.with_rule_config(
                    rule_config_output.output,
                    rule_config_tuple,
                    rule_config_output.has_hash_map,
                    rule_config_output.has_hash_set,
                );
            }
        }
        Ok(Err(err)) => {
            println!("Failed to convert rule source code to string: {err}, use empty template");
        }
        Err(err) => {
            println!("Rule source {rule_name} cannot be found in {rule_kind}, use empty template.");
            println!("Error: {err}");
        }
    }

    context
}

fn main() {
    let mut args = std::env::args();
    args.next();

    let rule_name = args.next().expect("expected rule name").to_case(Case::Snake);
    let mut rule_kind = RuleKind::ESLint;
    let mut tests_only = false;
    let mut safe_merge = true; // Default to safe merge

    // Parse remaining arguments
    for arg in args {
        if arg == "--tests-only" {
            tests_only = true;
        } else if arg == "--clean-state" {
            safe_merge = false;
            // When clean state is requested, we don't force tests_only
            // tests_only remains false unless explicitly set
        } else if let Ok(kind) = RuleKind::try_from(arg.as_str()) {
            rule_kind = kind;
        }
    }

    // If safe_merge is active (default), we force tests_only mode
    if safe_merge {
        tests_only = true;
    }

    let kebab_rule_name = rule_name.to_case(Case::Kebab);
    let camel_rule_name = rule_name.to_case(Case::Camel);

    if tests_only {
        if safe_merge {
            println!("🛡️ Running in SAFE MERGE mode (Default) - preserving existing tests");
            println!("   (Use --clean-state to overwrite completely)");
        } else {
            println!("⚠️ Running in CLEAN STATE mode - overwriting existing file");
        }
    }

    let rule_test_path = match rule_kind {
        RuleKind::ESLint => format!("{ESLINT_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::Jest => format!("{JEST_TEST_PATH}/{kebab_rule_name}.test.ts"),
        RuleKind::Typescript => format!("{TYPESCRIPT_ESLINT_TEST_PATH}/{kebab_rule_name}.test.ts"),
        RuleKind::Unicorn => format!("{UNICORN_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::Import => format!("{IMPORT_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::React => format!("{REACT_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::ReactPerf => format!("{REACT_PERF_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::JSXA11y => format!("{JSX_A11Y_TEST_PATH}/{kebab_rule_name}-test.js"),
        RuleKind::NextJS => format!("{NEXT_JS_TEST_PATH}/{kebab_rule_name}.test.ts"),
        RuleKind::JSDoc => format!("{JSDOC_TEST_PATH}/{camel_rule_name}.js"),
        RuleKind::Node => format!("{NODE_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::Promise => format!("{PROMISE_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::Vitest => format!("{VITEST_TEST_PATH}/{kebab_rule_name}.test.ts"),
        RuleKind::Regexp => format!("{REGEXP_TEST_PATH}/{kebab_rule_name}.ts"),
        RuleKind::Vue => format!("{VUE_TEST_PATH}/{kebab_rule_name}.js"),
        RuleKind::Oxc => String::new(),
    };
    let rule_src_path = match rule_kind {
        RuleKind::ESLint => format!("{ESLINT_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::Jest => format!("{JEST_RULES_PATH}/{kebab_rule_name}.ts"),
        RuleKind::Typescript => format!("{TYPESCRIPT_ESLINT_RULES_PATH}/{kebab_rule_name}.ts"),
        RuleKind::Unicorn => format!("{UNICORN_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::Import => format!("{IMPORT_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::React => format!("{REACT_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::ReactPerf => format!("{REACT_PERF_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::JSXA11y => format!("{JSX_A11Y_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::NextJS => format!("{NEXT_JS_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::JSDoc => format!("{JSDOC_RULES_PATH}/{camel_rule_name}.js"),
        RuleKind::Node => format!("{NODE_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::Promise => format!("{PROMISE_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::Vitest => format!("{VITEST_RULES_PATH}/{kebab_rule_name}.ts"),
        RuleKind::Regexp => format!("{REGEXP_RULES_PATH}/{kebab_rule_name}.ts"),
        RuleKind::Vue => format!("{VUE_RULES_PATH}/{kebab_rule_name}.js"),
        RuleKind::Oxc => String::new(),
    };
    let language = match rule_kind {
        RuleKind::Typescript | RuleKind::Oxc => "ts",
        RuleKind::NextJS => "tsx",
        RuleKind::React | RuleKind::ReactPerf | RuleKind::JSXA11y => "jsx",
        _ => "js",
    };

    // Determine context based on configuration
    // 1. Tier 1: Native Snapshot Codegen (Unicorn/Regexp)
    // For snapshot-based plugins, merge snapshot.md-derived cases with the JS-parsed cases
    let context = if uses_snapshot_tests(rule_kind) {
        println!("✅ Snapshot codegen succeeded!");
        // Parse both snapshot and the JS test file, then merge
        let snap_ctx = snapshot_codegen(rule_kind, &kebab_rule_name);
        let js_ctx = js_codegen(rule_kind, &rule_name, &rule_test_path, &rule_src_path, language);
        // Merge simple: concatenate pass/fail/fix cases and set has_filename if either has it
        let mut merged = snap_ctx;
        let mut merged_pass = merged.pass_cases.clone();
        let mut merged_fail = merged.fail_cases.clone();
        let mut merged_fix = merged.fix_cases.clone().unwrap_or_default();
        if !js_ctx.pass_cases.is_empty() {
            if merged_pass.is_empty() {
                merged_pass = js_ctx.pass_cases.clone();
            } else {
                merged_pass = format!("{},\n{}", merged_pass, js_ctx.pass_cases);
            }
        }
        if !js_ctx.fail_cases.is_empty() {
            if merged_fail.is_empty() {
                merged_fail = js_ctx.fail_cases.clone();
            } else {
                merged_fail = format!("{},\n{}", merged_fail, js_ctx.fail_cases);
            }
        }
        if let Some(js_fix) = js_ctx.fix_cases {
            if merged_fix.is_empty() {
                merged_fix = js_fix;
            } else {
                merged_fix = format!("{},\n{}", merged_fix, js_fix);
            }
        }

        merged.pass_cases = merged_pass;
        merged.fail_cases = merged_fail;
        if !merged_fix.is_empty() {
            merged.fix_cases = Some(merged_fix);
        }
        // if either context had filenames, mark has_filename
        merged = merged.with_filename(merged.has_filename || js_ctx.has_filename);
        merged
    }
    // 2. Tier 2: Jest/Vitest Snapshot Codegen
    else if uses_jest_snapshots(rule_kind) {
        jest_snapshot_codegen(rule_kind, &kebab_rule_name).unwrap_or_else(|| {
            js_codegen(rule_kind, &rule_name, &rule_test_path, &rule_src_path, language)
        })
    }
    // 3. Tier 3: MD Docs Codegen
    else if uses_md_docs(rule_kind) {
        md_docs_codegen(rule_kind, &kebab_rule_name).unwrap_or_else(|| {
            js_codegen(rule_kind, &rule_name, &rule_test_path, &rule_src_path, language)
        })
    }
    // 4. Tier 4: Fallback to JS Codegen
    else {
        js_codegen(rule_kind, &rule_name, &rule_test_path, &rule_src_path, language)
    };

    // Render template and write file
    if let Some(fix) = &context.fix_cases {
        println!("DEBUG: Context has fix_cases (len: {})", fix.len());
    } else {
        println!("DEBUG: Context has NO fix_cases");
    }
    let template = template::Template::with_context(&context);

    if tests_only {
        // Only update test section, preserve implementation
        if let Err(err) = template.render_tests_only(rule_kind, &rule_name, safe_merge) {
            eprintln!("failed to update tests for {kebab_rule_name}: {err}");
        }
        println!("✅ Test section updated successfully!");
        return; // Skip rules.rs updates and other modifications
    } else {
        // Full file generation
        if let Err(err) = template.render(rule_kind) {
            eprintln!("failed to render {kebab_rule_name} rule template: {err}");
        }
    }

    // Update rules.rs
    if let Err(err) = add_rules_entry(&context, rule_kind) {
        eprintln!("failed to add {kebab_rule_name} to rules file: {err}");
    }

    // Regenerate rule runner implementations
    if let Err(err) = generate_rule_runner_impl() {
        eprintln!("failed to generate RuleRunner impl for {kebab_rule_name}: {err}");
    }

    println!("🎉 Complete! Rule generation successful.");
}

fn generate_rule_runner_impl() -> Result<(), Box<dyn std::error::Error>> {
    use std::process::{Command, Stdio};

    println!("Generating RuleRunner impl...");
    let output = Command::new("cargo")
        .args(["run", "-p", "oxc_linter_codegen"])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()?;

    if !output.status.success() {
        return Err("Failed to run oxc_linter_codegen".into());
    }

    Ok(())
}

fn get_mod_name(rule_kind: RuleKind) -> String {
    match rule_kind {
        RuleKind::ESLint => "eslint".into(),
        RuleKind::Import => "import".into(),
        RuleKind::Typescript => "typescript".into(),
        RuleKind::Jest => "jest".into(),
        RuleKind::React => "react".into(),
        RuleKind::ReactPerf => "react_perf".into(),
        RuleKind::Unicorn => "unicorn".into(),
        RuleKind::JSDoc => "jsdoc".into(),
        RuleKind::JSXA11y => "jsx_a11y".into(),
        RuleKind::Oxc => "oxc".into(),
        RuleKind::NextJS => "nextjs".into(),
        RuleKind::Promise => "promise".into(),
        RuleKind::Vitest => "vitest".into(),
        RuleKind::Node => "node".into(),
        RuleKind::Regexp => "regexp".into(),
        RuleKind::Vue => "vue".into(),
    }
}

/// Adds a module definition for the given rule to the `rules.rs` file, and adds the rule to the
/// `declare_all_lint_rules!` macro block.
fn add_rules_entry(ctx: &Context, rule_kind: RuleKind) -> Result<(), Box<dyn std::error::Error>> {
    let rules_path = "crates/oxc_linter/src/rules.rs";
    let mut rules = std::fs::read_to_string(rules_path)?;

    let mod_name = get_mod_name(rule_kind);
    let mod_def = format!("mod {mod_name}");
    let Some(mod_start) = rules.find(&mod_def) else {
        return Err(format!("failed to find '{mod_def}' in {rules_path}").into());
    };
    let mod_end = &rules[mod_start..]
        .find('}')
        .ok_or(format!("failed to find end of '{mod_def}' module in {rules_path}"))?;
    let mod_rules = &rules[mod_start..(*mod_end + mod_start)];

    // Check if the rule mod def already exists
    let rule_mod_def = format!("pub mod {};", ctx.snake_rule_name);
    let mut needs_mod_insertion = true;

    if mod_rules.contains(&rule_mod_def) {
        needs_mod_insertion = false;
        println!("Rule module '{}' already exists, skipping mod insertion", ctx.snake_rule_name);
    }

    // Insert the rule mod def if it doesn't exist
    if needs_mod_insertion {
        // Find the rule name (`pub mod xyz;`) that comes alphabetically before the new rule mod def,
        // otherwise just append it to the mod.
        let rule_mod_def_start = mod_rules
        .lines()
        .filter_map(|line| line.split_once("pub mod ").map(|(_, rest)| rest))
        .position(|rule_mod| rule_mod < rule_mod_def.as_str())
        .map(|i| i + 1)
        .and_then(|i| rules[mod_start + i..].find("pub mod ").map(|j| i + j))
        .ok_or(format!(
            "failed to find where to insert the new rule mod def ({rule_mod_def}) in {rules_path}"
        ))?;

        rules.insert_str(
            mod_start + rule_mod_def_start,
            &format!("    pub mod {};\n", ctx.snake_rule_name),
        );
    }
    // then, insert `{mod_name}::{rule_name};` in the `declare_all_lint_rules!` macro block
    // in the correct position, alphabetically.
    let declare_all_lint_rules_start = rules
        .find("declare_all_lint_rules!")
        .ok_or(format!("failed to find 'declare_all_lint_rules!' in {rules_path}"))?;
    let rule_def = format!("{mod_name}::{},", ctx.snake_rule_name);
    let mut needs_rule_insertion = true;

    if rules[declare_all_lint_rules_start..].contains(&rule_def) {
        needs_rule_insertion = false;
        println!(
            "Rule '{}::{}' already declared, skipping rule insertion",
            mod_name, ctx.snake_rule_name
        );
    }

    // Insert the rule declaration if it doesn't exist
    if needs_rule_insertion {
        let iter = rules[declare_all_lint_rules_start..]
            .lines()
            .scan(0, |acc, line| {
                let current_offset = *acc;
                *acc += line.len() + 1; // +1 for newline
                Some((current_offset, line))
            })
            .peekable()
            .skip_while(|(_, line)| !line.trim().starts_with(&format!("{mod_name}::")));

        let new_rule = format!("{mod_name}::{}", ctx.snake_rule_name);
        let mut insert_pos = None;

        for (offset, line) in iter {
            let trimmed = line.trim().trim_end_matches(',');
            if !trimmed.starts_with(&format!("{mod_name}::")) {
                // We've reached the next plugin section or the end of the macro
                insert_pos = Some(offset);
                break;
            }

            // Compare alphabetically
            if trimmed > new_rule.as_str() {
                insert_pos = Some(offset);
                break;
            }
        }

        let insert_pos =
            insert_pos.unwrap_or_else(|| rules[declare_all_lint_rules_start..].rfind('}').unwrap());

        let insert_position = declare_all_lint_rules_start + insert_pos - 1;

        rules.insert_str(
            insert_position,
            &format!(
                "\n    {mod_name}::{rule_name},",
                mod_name = mod_name,
                rule_name = ctx.snake_rule_name
            ),
        );
    }

    // Only write if we made changes
    if needs_mod_insertion || needs_rule_insertion {
        std::fs::write(rules_path, rules)?;
        println!("Updated {rules_path}",);
    } else {
        println!("No changes needed - rule already exists in {rules_path}",);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_pattern_type_map() {
        let source = r"array.map(x => `test ${x}`)";
        assert_eq!(detect_pattern_type(source), "Array.map() with template literal");
    }

    #[test]
    fn test_detect_pattern_type_spread() {
        let source = "...otherTests";
        assert_eq!(detect_pattern_type(source), "SpreadElement");
    }

    #[test]
    fn test_execute_array_expression_simple() {
        let source = r"[1, 2, 3].map(x => `test${x}`)";
        let result = execute_array_expression_sandboxed(source);
        assert!(result.is_some());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 3);
        assert_eq!(tests[0], "test1");
    }

    #[test]
    fn test_get_upstream_test_url_eslint() {
        let url = get_upstream_test_url(RuleKind::ESLint, "no_extra_boolean_cast");
        assert!(url.contains("eslint/eslint"));
        assert!(url.contains("no-extra-boolean-cast.js"));
    }
}
