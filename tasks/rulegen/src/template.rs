use std::{
    fs::File,
    io::{Error, Write},
    path::{Path, PathBuf},
    process::{Child, Command},
};

use handlebars::Handlebars;
use lazy_regex::Regex;
use rulegen::safe_merge;

use crate::{Context, RuleKind};

const RULE_TEMPLATE: &str = include_str!("../template.txt");

pub struct Template<'a> {
    context: &'a Context,
    registry: Handlebars<'a>,
}

impl<'a> Template<'a> {
    pub fn with_context(context: &'a Context) -> Self {
        let mut registry = handlebars::Handlebars::new();
        registry.register_escape_fn(handlebars::no_escape);
        Self { context, registry }
    }

    fn get_output_path(&self, rule_kind: RuleKind) -> PathBuf {
        let base_path = match rule_kind {
            RuleKind::ESLint => Path::new("crates/oxc_linter/src/rules/eslint"),
            RuleKind::Jest => Path::new("crates/oxc_linter/src/rules/jest"),
            RuleKind::Typescript => Path::new("crates/oxc_linter/src/rules/typescript"),
            RuleKind::Unicorn => Path::new("crates/oxc_linter/src/rules/unicorn"),
            RuleKind::Import => Path::new("crates/oxc_linter/src/rules/import"),
            RuleKind::React => Path::new("crates/oxc_linter/src/rules/react"),
            RuleKind::ReactPerf => Path::new("crates/oxc_linter/src/rules/react_perf"),
            RuleKind::JSXA11y => Path::new("crates/oxc_linter/src/rules/jsx_a11y"),
            RuleKind::Oxc => Path::new("crates/oxc_linter/src/rules/oxc"),
            RuleKind::NextJS => Path::new("crates/oxc_linter/src/rules/nextjs"),
            RuleKind::JSDoc => Path::new("crates/oxc_linter/src/rules/jsdoc"),
            RuleKind::Node => Path::new("crates/oxc_linter/src/rules/node"),
            RuleKind::Promise => Path::new("crates/oxc_linter/src/rules/promise"),
            RuleKind::Vitest => Path::new("crates/oxc_linter/src/rules/vitest"),
            RuleKind::Regexp => Path::new("crates/oxc_linter/src/rules/regexp"),
            RuleKind::Vue => Path::new("crates/oxc_linter/src/rules/vue"),
        };
        base_path.join(format!("{}.rs", self.context.snake_rule_name))
    }

    pub fn render(&self, rule_kind: RuleKind) -> Result<(), Error> {
        let rendered = self
            .registry
            .render_template(RULE_TEMPLATE, &handlebars::to_json(self.context))
            .unwrap();

        // DEBUG
        let json = serde_json::to_string_pretty(&self.context).unwrap();
        println!("DEBUG JSON: {}", json);

        let out_path = self.get_output_path(rule_kind);
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        File::create(out_path.clone())?.write_all(rendered.as_bytes())?;
        println!("Saved file to {}", out_path.display());

        let res =
            format_rule_output(&out_path).map(|mut child| child.wait().expect("failed to format"));

        match res {
            Ok(exit_status) if exit_status.success() => println!("Formatted rule file"),
            Ok(exit_status) => println!("Failed to format rule file: exited with {exit_status}"),
            Err(e) => println!("Failed to format rule file: {e}"),
        }
        self.run_rustfmt(&out_path);

        Ok(())
    }

    fn run_rustfmt(&self, path: &Path) {
        let res = format_rule_output(path).map(|mut child| child.wait().expect("failed to format"));

        match res {
            Ok(exit_status) if exit_status.success() => println!("Formatted rule file"),
            Ok(exit_status) => println!("Failed to format rule file: exited with {exit_status}"),
            Err(e) => println!("Failed to format rule file: {e}"),
        }
    }

    pub fn render_tests_only(
        &self,
        rule_kind: RuleKind,
        _rule_name: &str,
        safe_merge: bool,
    ) -> Result<(), Error> {
        // First render the full template to get new test section
        let rendered = self
            .registry
            .render_template(RULE_TEMPLATE, &handlebars::to_json(self.context))
            .unwrap();

        // Extract test section from rendered template
        let mut new_test_section = extract_test_section(&rendered)
            .ok_or_else(|| Error::other("No test section found in generated template"))?;

        // Get path to existing file
        let path = self.get_output_path(rule_kind);

        // Read existing file
        let existing_content = std::fs::read_to_string(&path).map_err(|_| {
            Error::other(format!("Failed to read existing file: {}", path.display()))
        })?;

        if safe_merge {
            if let Some((old_pass, old_fail, old_fix)) =
                safe_merge::parse_existing_tests(&existing_content)
            {
                // Parse new tests from context
                let new_pass = safe_merge::parse_raw_cases(&self.context.pass_cases);
                let new_fail = safe_merge::parse_raw_cases(&self.context.fail_cases);
                let new_fix = self
                    .context
                    .fix_cases
                    .as_ref()
                    .map(|s| safe_merge::parse_raw_cases(s))
                    .unwrap_or_default();

                let merged_pass = safe_merge::merge_tests(old_pass, new_pass);
                let merged_fail = safe_merge::merge_tests(old_fail, new_fail);
                let merged_fix = safe_merge::merge_tests(old_fix, new_fix);

                let fix_section = if !merged_fix.is_empty() {
                    format!(
                        r#"
    let fix = vec![
        {}
    ];"#,
                        merged_fix.join(",\n\t\t")
                    )
                } else {
                    String::new()
                };

                let tester_call = if !merged_fix.is_empty() {
                    format!(
                        "Tester::new({}::NAME, {}::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();",
                        self.context.pascal_rule_name, self.context.pascal_rule_name
                    )
                } else {
                    format!(
                        "Tester::new({}::NAME, {}::PLUGIN, pass, fail).test_and_snapshot();",
                        self.context.pascal_rule_name, self.context.pascal_rule_name
                    )
                };

                // Construct new test section
                new_test_section = format!(
                    r#"
#[test]
fn test() {{
    use crate::tester::Tester;

    let pass = vec![
        {}
    ];

    let fail = vec![
        {}
    ];{}

    {}
}}
"#,
                    merged_pass.join(",\n\t\t"),
                    merged_fail.join(",\n\t\t"),
                    fix_section,
                    tester_call
                );
                println!(
                    "✅ Merged {} pass, {} fail, and {} fix tests.",
                    merged_pass.len(),
                    merged_fail.len(),
                    merged_fix.len()
                );
            } else {
                println!("⚠️ Failed to parse existing tests, falling back to overwrite.");
            }
        }

        // Replace test section
        let updated_content = replace_test_section(&existing_content, &new_test_section)
            .ok_or_else(|| Error::other("No test section found in existing file"))?;

        // Verify implementation is preserved
        if !updated_content.contains("impl Rule for") {
            return Err(Error::other("Implementation code would be lost - aborting!"));
        }

        // Write updated file
        let mut file = File::create(&path)?;
        file.write_all(updated_content.as_bytes())?;
        println!("✅ Updated test section in {}", path.display());

        self.run_rustfmt(&path);

        Ok(())
    }
}

fn extract_test_section(content: &str) -> Option<String> {
    // Match from #[test] to the end of the test function
    let re = Regex::new(r"(?s)(#\[test\]\s+fn test\(\) \{.*?\n\})").ok()?;
    re.captures(content).map(|cap| cap[1].to_string())
}

fn replace_test_section(original: &str, new_section: &str) -> Option<String> {
    let re = Regex::new(r"(?s)#\[test\]\s+fn test\(\) \{.*?\n\}").ok()?;

    if !re.is_match(original) {
        return None;
    }

    Some(re.replace(original, new_section).to_string())
}

fn format_rule_output(path: &Path) -> Result<Child, Error> {
    Command::new("cargo").arg("fmt").arg("--").arg(path).spawn()
}
