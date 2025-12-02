#[derive(Debug, Clone)]
pub struct TestCase {
    pub code: String,
    pub config: Option<String>,
    pub is_invalid: bool,
}

use oxc_tasks_common::agent;

/// Generate test cases from Jest/Vitest snapshots
/// This parses .snap files which contain the actual test output
pub fn jest_snapshot_codegen(owner: &str, repo: &str, rule_name: &str) -> Vec<TestCase> {
    // Common snapshot path patterns
    // 1. src/rules/__tests__/__snapshots__/{rule}.test.ts.snap (jest-community/eslint-plugin-jest)
    // 2. src/rules/__tests__/__snapshots__/{rule}.test.js.snap
    // 3. __tests__/__snapshots__/{rule}.test.js.snap
    // 4. tests/lib/rules/__snapshots__/{rule}.js.snap

    let paths = [
        format!("src/rules/__tests__/__snapshots__/{}.test.ts.snap", rule_name),
        format!("src/rules/__tests__/__snapshots__/{}.test.js.snap", rule_name),
        format!("__tests__/__snapshots__/{}.test.js.snap", rule_name),
        format!("tests/lib/rules/__snapshots__/{}.js.snap", rule_name),
    ];

    for path in paths {
        let url = format!("https://raw.githubusercontent.com/{}/{}/main/{}", owner, repo, path);
        // Also try 'master' branch if 'main' fails?
        // For now let's assume main, or we can try both.

        println!("   📸 Checking snapshot URL: {}", url);

        if let Ok(mut response) = agent().get(&url).call() {
            if response.status() == 200 {
                if let Ok(content) = response.body_mut().read_to_string() {
                    println!("   ✅ Found snapshot at: {}", url);
                    return parse_jest_snapshot(&content);
                }
            }
        }
    }

    println!("   ⚠️  Could not find snapshot file for {}", rule_name);
    vec![]
}

/// Parse a Jest .snap file content
/// Format:
/// exports[`rule name > valid > 1`] = `
/// code
/// `;
pub fn parse_jest_snapshot(content: &str) -> Vec<TestCase> {
    let mut tests = Vec::new();

    // Simple line-based parser
    // 1. Find lines starting with "exports[`"
    // 2. Extract the test name (valid/invalid)
    // 3. Extract the content between backticks

    let lines: Vec<&str> = content.lines().collect();
    let mut current_test: Option<TestCase> = None;
    let mut in_snapshot = false;
    let mut buffer = String::new();

    for line in lines {
        if line.starts_with("exports[`") {
            // Save previous test if exists
            if let Some(test) = current_test.take() {
                tests.push(test);
            }

            // Start new test
            let is_invalid =
                line.contains("invalid") || line.contains("fail") || line.contains("error");
            // If it doesn't explicitly say invalid/fail, check if it says valid/pass
            // Actually, usually snapshots are for errors (invalid cases).
            // Valid cases often don't have snapshots unless they output code (fixer).
            // But the user said "You get 2–5× more tests".

            // Let's assume:
            // - If test name contains "valid" -> valid
            // - If test name contains "invalid" -> invalid
            // - Default to invalid if unclear (snapshots usually capture errors)

            let is_valid = line.contains("valid") || line.contains("pass");
            let final_is_invalid = is_invalid || !is_valid;

            current_test =
                Some(TestCase { code: String::new(), config: None, is_invalid: final_is_invalid });

            in_snapshot = true;
            buffer.clear();
        } else if in_snapshot {
            if line.trim() == "`;" {
                // End of snapshot
                if let Some(ref mut test) = current_test {
                    test.code = buffer.trim().to_string();
                    // Handle escaped backticks and newlines if needed
                    // Jest snapshots escape backticks as \` and newlines are literal
                }
                in_snapshot = false;
            } else {
                // Append line to buffer
                if !buffer.is_empty() {
                    buffer.push('\n');
                }
                buffer.push_str(line);
            }
        }
    }

    // Push last test
    if let Some(test) = current_test {
        tests.push(test);
    }

    tests
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_jest_snapshot() {
        let content = r#"
exports[`no-disabled-tests > valid > 1`] = `
describe('foo', () => {
  it('bar', () => {
    expect(true).toBe(true);
  });
});
`;

exports[`no-disabled-tests > invalid > 1`] = `
describe.skip('foo', () => {
  it('bar', () => {
    expect(true).toBe(true);
  });
});
`;
"#;
        let tests = parse_jest_snapshot(content);
        assert_eq!(tests.len(), 2);
        assert!(!tests[0].is_invalid);
        assert!(tests[0].code.contains("describe('foo'"));
        assert!(tests[1].is_invalid);
        assert!(tests[1].code.contains("describe.skip"));
    }
}
