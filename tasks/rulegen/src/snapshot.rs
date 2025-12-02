/// Snapshot parser for unicorn/regexp .md snapshot files
///
/// This module parses ESLint snapshot files and extracts test cases.
/// Snapshots contain fully-expanded test inputs, bypassing the need for
/// JS execution during codegen.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotTestCase {
    pub test_number: usize,
    pub test_type: TestType,
    pub code_summary: String,
    pub input_code: String,
    pub options: Option<String>, // JSON string
    pub output_code: Option<String>,
    pub filename: Option<String>,
}

impl SnapshotTestCase {
    /// Convert snapshot test case to the format expected by existing TestCase codegen
    /// Returns (code, config, output) matching TestCase fields
    pub fn to_test_parts(&self) -> (String, Option<String>, Option<String>, Option<String>) {
        (
            self.input_code.clone(),
            self.options.clone(),
            self.output_code.clone(),
            self.filename.clone(),
        )
    }

    /// Check if this is an invalid test (fail case) or valid test (pass case)
    pub fn is_invalid(&self) -> bool {
        matches!(self.test_type, TestType::Invalid)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestType {
    Invalid,
    Valid,
}

/// Clean snapshot code by removing line numbers and special characters
///
/// Example input:
/// ```text
/// `␊
///   1 | if (foo === 1) {}␊
///   2 | else if (foo === 2) {}␊
/// `
/// ```
///
/// Output:
/// ```text
/// if (foo === 1) {}
/// else if (foo === 2) {}
/// ```
pub fn clean_snapshot_code(code: &str) -> String {
    let mut code = code.trim().to_string();

    // Remove leading/trailing backticks
    if code.starts_with('`') {
        code = code[1..].to_string();
    }
    if code.ends_with('`') {
        code = code[..code.len() - 1].to_string();
    }

    // Replace ␊ with actual newlines
    code = code.replace('␊', &String::from("\n"));

    // Remove line numbers (format: "  1 | code")
    let lines: Vec<String> = code
        .lines()
        .filter_map(|line| {
            // Match "  123 | code" pattern
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix(|c: char| c.is_numeric()) {
                if let Some(code) = rest.strip_prefix(" | ").or_else(|| rest.strip_prefix("|")) {
                    return Some(code.to_string());
                }
            }
            // Keep non-empty lines without numbers
            if line.trim().is_empty() { None } else { Some(line.trim().to_string()) }
        })
        .collect();

    lines.join("\n")
}

/// Parse a snapshot .md file and extract all test cases
pub fn parse_snapshot_file(content: &str) -> Vec<SnapshotTestCase> {
    use lazy_regex::regex;

    // Match test headers: ## invalid(1): description
    let test_header_re = regex!(r"##\s+(invalid|valid)\((\d+)\):\s*(.+)");

    let mut test_cases = Vec::new();
    let matches: Vec<_> = test_header_re.captures_iter(content).collect();

    // Find all test headers
    for (i, cap) in matches.iter().enumerate() {
        let test_type = match &cap[1] {
            "invalid" => TestType::Invalid,
            "valid" => TestType::Valid,
            _ => continue,
        };
        let test_number: usize = cap[2].parse().unwrap_or(0);
        let code_summary = cap[3].trim().to_string();

        let header_end = cap.get(0).unwrap().end();

        // Find the content between this header and the next (or end of file)
        let next_header_start = if i + 1 < matches.len() {
            matches[i + 1].get(0).unwrap().start()
        } else {
            content.len()
        };

        let section_content = &content[header_end..next_header_start];

        // Extract Input section
        let raw_input_section = extract_section(section_content, "Input").unwrap_or_default();
        let input_code = clean_snapshot_code(&raw_input_section);

        // Extract filename from Input header or comment.
        // Priorities:
        // 1) If header line contains a single-quoted filename (e.g. `> Input 'src/foo.js'`), use it.
        // 2) If input code contains a comment like /* Filename: foo.js */ or /* Filename foo.js */, use it.
        let filename = {
            use lazy_regex::Regex;
            // 1) Try header line pattern in section_content
            let header_re = Regex::new(r"(?m)>\s*Input\s*'([^']+)'").ok();
            if let Some(re) = header_re {
                if let Some(cap) = re.captures(section_content) {
                    Some(cap.get(1).unwrap().as_str().trim().to_string())
                } else {
                    // 2) Try comment pattern inside input code - allow optional colon after Filename
                    let comment_re = Regex::new(r"/\*\s*Filename:?\s*(.+?)\s*\*/").ok();
                    comment_re
                        .and_then(|r| r.captures(&input_code))
                        .and_then(|cap| Some(cap.get(1).unwrap().as_str().trim().to_string()))
                }
            } else {
                // Fallback to comment pattern
                let comment_re = Regex::new(r"/\*\s*Filename:?\s*(.+?)\s*\*/").ok();
                comment_re
                    .and_then(|r| r.captures(&input_code))
                    .and_then(|cap| Some(cap.get(1).unwrap().as_str().trim().to_string()))
            }
        };

        // Extract Options section (optional)
        let options = extract_section(section_content, "Options").map(|s| clean_snapshot_code(&s));

        // Extract Output section (optional)
        let output_code =
            extract_section(section_content, "Output").map(|s| clean_snapshot_code(&s));

        test_cases.push(SnapshotTestCase {
            test_number,
            test_type,
            code_summary,
            input_code,
            options,
            output_code,
            filename,
        });
    }

    test_cases
}

/// Extract a section (Input, Options, Output) from snapshot content
fn extract_section(content: &str, section_name: &str) -> Option<String> {
    use lazy_regex::Regex;

    // Match "> SectionName\n    content" - match content until next section marker
    // Using DOTALL mode with (?s) to match newlines with .
    // Allow optional trailing text on the same header line (e.g. `> Input 'src/foo.js'`)
    let pattern = format!(r"(?s)>\s*{}\b[^\n]*\n\s*(.+?)(?:\n>|\n##|\z)", section_name);
    let re = Regex::new(&pattern).ok()?;

    re.captures(content).and_then(|cap| cap.get(1)).map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================
    // PHASE 1: Unit Tests for Code Cleaning
    // ========================================

    #[test]
    fn test_clean_snapshot_code_removes_line_numbers() {
        let input = r#"`␊
      1 | if (foo === 1) {}␊
      2 | else if (foo === 2) {}␊
    `"#;

        let expected = "if (foo === 1) {}\nelse if (foo === 2) {}";
        let actual = clean_snapshot_code(input);

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_clean_snapshot_code_removes_special_chars() {
        let input = "`␊foo␊bar␊`";

        let expected = "foo\nbar";
        let actual = clean_snapshot_code(input);

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_clean_preserves_multiline_structure() {
        let input = r#"`␊
      1 | function foo() {␊
      2 |   if (a) {␊
      3 |     return true;␊
      4 |   }␊
      5 | }␊
    `"#;

        let result = clean_snapshot_code(input);

        assert!(result.contains("function foo()"));
        assert!(result.contains("if (a)"));
        assert!(result.contains("return true"));

        // Verify structure is preserved
        let lines: Vec<&str> = result.lines().collect();
        assert!(lines.len() > 1);
    }

    // ========================================
    // PHASE 2: Integration Tests for Parsing
    // ========================================

    #[test]
    fn test_parse_simple_invalid_test() {
        let snapshot_content = r#"# Snapshot report for `test/prefer-switch.js`

## invalid(1): if (foo === 1) {} else if (foo === 2) {}
> Input

    `␊
      1 | if (foo === 1) {}␊
      2 | else if (foo === 2) {}␊
    `

> Output

    `␊
      1 | switch (foo) {␊
      2 | case 1: {}␊
      3 | }␊
    `
"#;

        let test_cases = parse_snapshot_file(snapshot_content);

        assert_eq!(test_cases.len(), 1);
        assert_eq!(test_cases[0].test_number, 1);
        assert_eq!(test_cases[0].test_type, TestType::Invalid);
        assert!(test_cases[0].input_code.contains("if (foo === 1)"));
        assert!(test_cases[0].output_code.as_ref().unwrap().contains("switch (foo)"));
    }

    #[test]
    fn test_parse_test_with_options() {
        let snapshot_content = r#"## invalid(1): test with options
> Input

    `␊
      1 | if (foo === 1) {}␊
    `

> Options

    `␊
    [␊
      {␊
        "minimumCases": 2␊
      }␊
    ]␊
    `
"#;

        let test_cases = parse_snapshot_file(snapshot_content);

        assert_eq!(test_cases.len(), 1);
        assert!(test_cases[0].options.is_some());
        let options = test_cases[0].options.as_ref().unwrap();
        assert!(options.contains("minimumCases"));
        assert!(options.contains("2"));
    }

    #[test]
    fn test_parse_multiple_test_cases() {
        let snapshot_content = r#"## invalid(1): test 1
> Input
    `␊1 | code1␊`

## invalid(2): test 2
> Input
    `␊1 | code2␊`

## invalid(3): test 3
> Input
    `␊1 | code3␊`
"#;

        let test_cases = parse_snapshot_file(snapshot_content);

        assert_eq!(test_cases.len(), 3);
        assert_eq!(test_cases[0].test_number, 1);
        assert_eq!(test_cases[1].test_number, 2);
        assert_eq!(test_cases[2].test_number, 3);
    }

    // ========================================
    // PHASE 3: Integration Tests for TestCase Creation
    // ========================================

    #[test]
    fn test_snapshot_to_testcase_conversion() {
        // Snapshot test case
        let snapshot_test = SnapshotTestCase {
            test_number: 1,
            test_type: TestType::Invalid,
            code_summary: "simple test".to_string(),
            input_code: "if (foo === 1) {}".to_string(),
            options: None,
            output_code: None,
        };

        // Convert to TestCase parts (code, config, output)
        let (code, config, output, _filename) = snapshot_test.to_test_parts();

        // Verify it matches format expected by Context
        assert_eq!(code, "if (foo === 1) {}");
        assert!(config.is_none());
        assert!(output.is_none());
    }

    #[test]
    fn test_snapshot_with_options_to_testcase() {
        let snapshot_test = SnapshotTestCase {
            test_number: 1,
            test_type: TestType::Invalid,
            code_summary: "test with config".to_string(),
            input_code: "if (foo === 1) {}".to_string(),
            options: Some(r#"[{"minimumCases": 2}]"#.to_string()),
            output_code: None,
        };

        let (code, config, output, _filename) = snapshot_test.to_test_parts();

        // Verify options are converted to config
        assert_eq!(code, "if (foo === 1) {}");
        assert!(config.is_some());
        assert!(config.unwrap().contains("minimumCases"));
        assert!(output.is_none());
    }

    // ========================================
    // PHASE 4: End-to-End Integration Tests
    // ========================================

    // Note: E2E tests verify the snapshot parser produces usable output
    // Full validation is done via integration test with real prefer-switch data
    #[test]
    fn test_e2e_snapshot_basic_structure() {
        let snapshot_content = r#"## invalid(1): simple test
> Input
    `␊1 | if (foo === 1) {}␊`
"#;

        // Parse snapshot
        let snapshot_cases = parse_snapshot_file(snapshot_content);

        assert_eq!(snapshot_cases.len(), 1);
        assert!(snapshot_cases[0].input_code.contains("if (foo === 1)"));
        assert!(snapshot_cases[0].is_invalid());
    }

    #[test]
    fn test_e2e_snapshot_with_options() {
        let snapshot_content = r#"## invalid(1): test with options
> Input
    `␊1 | if (foo === 1) {}␊`

> Options
    `␊[␊{"minimumCases": 2}␊]␊`
"#;

        let snapshot_cases = parse_snapshot_file(snapshot_content);

        assert_eq!(snapshot_cases.len(), 1);
        assert!(snapshot_cases[0].options.is_some());
        let (_, config, _, _filename) = snapshot_cases[0].to_test_parts();
        assert!(config.unwrap().contains("minimumCases"));
    }

    #[test]
    fn test_e2e_snapshot_with_fixer_output() {
        let snapshot_content = r#"## invalid(1): test with fixer
> Input
    `␊1 | if (foo === 1) {}␊`

> Output
    `␊1 | switch (foo) { case 1: {} }␊`
"#;

        let snapshot_cases = parse_snapshot_file(snapshot_content);

        assert_eq!(snapshot_cases.len(), 1);
        let (code, _, output, _filename) = snapshot_cases[0].to_test_parts();

        assert!(code.contains("if (foo === 1)"));
        assert!(output.is_some());
        assert!(output.unwrap().contains("switch (foo)"));
    }
}
