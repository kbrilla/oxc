use lazy_regex::regex;
use oxc_tasks_common::agent;

#[derive(Debug, Clone)]
pub struct MDDocTest {
    pub code: String,
    pub config: Option<String>,
    pub is_invalid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MdParseStrategy {
    EslintCore,           // ### Incorrect code / ### Correct code
    UnicornStyle,         // ### Invalid / ### Valid
    FallbackFirstInvalid, // no headers → first block = invalid
}

pub fn md_docs_codegen(plugin_name: &str, kebab_rule_name: &str, url: &str) -> Vec<MDDocTest> {
    let content = match agent().get(url).call().and_then(|mut res| res.body_mut().read_to_string())
    {
        Ok(c) => c,
        Err(e) => {
            println!("   ⚠️  Failed to fetch MD docs: {}", e);
            return vec![];
        }
    };

    parse_md_docs(plugin_name, kebab_rule_name, &content)
}

/// Parse flat recommend.md (security plugin quirk)
fn parse_flat_recommend_md(content: &str, rule_name: &str) -> Vec<MDDocTest> {
    // eslint-plugin-security has a single README or recommend.md
    // We need to find the section for the specific rule
    // Header format: "## rule-name" or "### rule-name"

    // 1. Find the start of the rule section
    let rule_header = format!("## {}", rule_name);
    let start_pos =
        content.find(&rule_header).or_else(|| content.find(&format!("### {}", rule_name)));

    if let Some(start) = start_pos {
        // 2. Find the end of the section (next header of same level)
        let rest = &content[start + rule_header.len()..];
        let end_pos = rest.find("\n## ").unwrap_or(rest.len());
        let rule_section = &rest[..end_pos];

        // 3. Parse code blocks from this section using prose-only fallback
        return parse_prose_only(rule_section);
    }

    vec![]
}

// This function is a placeholder and needs to be implemented
fn parse_prose_only(content: &str) -> Vec<MDDocTest> {
    let (invalid, valid) = extract_fallback(content); // Using fallback as a temporary solution
    let mut tests = Vec::new();
    for code in invalid {
        tests.push(MDDocTest { code, config: None, is_invalid: true });
    }
    for code in valid {
        tests.push(MDDocTest { code, config: None, is_invalid: false });
    }
    tests
}

pub fn parse_md_docs(plugin_name: &str, rule_name: &str, content: &str) -> Vec<MDDocTest> {
    // Check for per-plugin quirks first
    if let Some(quirk) = PLUGIN_QUIRKS.iter().find(|(p, _)| *p == plugin_name) {
        return handle_quirk(quirk.1, content, rule_name);
    }

    let (invalid, valid) = extract_tests(content);

    let mut tests = Vec::new();
    for code in invalid {
        tests.push(MDDocTest { code, config: None, is_invalid: true });
    }
    for code in valid {
        tests.push(MDDocTest { code, config: None, is_invalid: false });
    }
    tests
}

pub fn detect_strategy(content: &str) -> MdParseStrategy {
    let has_incorrect = content.contains("### Incorrect code");
    let has_invalid = content.contains("### Invalid");

    if has_incorrect {
        MdParseStrategy::EslintCore
    } else if has_invalid {
        MdParseStrategy::UnicornStyle
    } else {
        MdParseStrategy::FallbackFirstInvalid
    }
}

pub fn extract_tests(content: &str) -> (Vec<String>, Vec<String>) {
    let strategy = detect_strategy(content);
    match strategy {
        MdParseStrategy::EslintCore => extract_core_style(content),
        MdParseStrategy::UnicornStyle => extract_unicorn_style(content),
        MdParseStrategy::FallbackFirstInvalid => extract_fallback(content),
    }
}

fn extract_core_style(content: &str) -> (Vec<String>, Vec<String>) {
    let invalid_re = regex!(r"(?s)### Incorrect code\s*```[^\n]*\n(.*?)\n```");
    let valid_re = regex!(r"(?s)### Correct code\s*```[^\n]*\n(.*?)\n```");

    let invalid = invalid_re.captures_iter(content).map(|c| c[1].trim().to_string()).collect();
    let valid = valid_re.captures_iter(content).map(|c| c[1].trim().to_string()).collect();
    (invalid, valid)
}

fn extract_unicorn_style(content: &str) -> (Vec<String>, Vec<String>) {
    let invalid_re = regex!(r"(?s)### Invalid\s*```[^\n]*\n(.*?)\n```");
    let valid_re = regex!(r"(?s)### Valid\s*```[^\n]*\n(.*?)\n```");

    let invalid = invalid_re.captures_iter(content).map(|c| c[1].trim().to_string()).collect();
    let valid = valid_re.captures_iter(content).map(|c| c[1].trim().to_string()).collect();
    (invalid, valid)
}

fn extract_fallback(content: &str) -> (Vec<String>, Vec<String>) {
    let blocks: Vec<_> = content
        .split("```")
        .skip(1)
        .step_by(2)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if blocks.is_empty() {
        (vec![], vec![])
    } else {
        (vec![blocks[0].clone()], blocks[1..].to_vec())
    }
}

// --- Quirks Handling ---

#[derive(Clone, Copy)]
enum Quirk {
    FlatRecommendMd,
    GlimmerGjsGts,
    MdxMixed,
    AstroComponents,
}

const PLUGIN_QUIRKS: &[(&str, Quirk)] = &[
    ("eslint-plugin-security", Quirk::FlatRecommendMd),
    ("eslint-plugin-ember", Quirk::GlimmerGjsGts),
    ("eslint-plugin-mdx", Quirk::MdxMixed),
    ("eslint-plugin-astro", Quirk::AstroComponents),
];

fn handle_quirk(quirk: Quirk, content: &str, rule_name: &str) -> Vec<MDDocTest> {
    match quirk {
        Quirk::FlatRecommendMd => parse_flat_recommend_md(content, rule_name),
        Quirk::GlimmerGjsGts => parse_glimmer_templates(content),
        Quirk::MdxMixed => parse_mdx_mixed(content),
        Quirk::AstroComponents => parse_standard_md(content),
    }
}

fn parse_standard_md(content: &str) -> Vec<MDDocTest> {
    let (invalid, valid) = extract_tests(content);
    let mut tests = Vec::new();
    for code in invalid {
        tests.push(MDDocTest { code, config: None, is_invalid: true });
    }
    for code in valid {
        tests.push(MDDocTest { code, config: None, is_invalid: false });
    }
    tests
}

fn parse_glimmer_templates(content: &str) -> Vec<MDDocTest> {
    // Placeholder: treat as standard MD for now
    parse_standard_md(content)
}

fn parse_mdx_mixed(content: &str) -> Vec<MDDocTest> {
    // Placeholder: treat as standard MD for now
    parse_standard_md(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eslint_core_style() {
        let content = r#"
### Incorrect code

```js
var x = 1;
```

### Correct code

```js
const x = 1;
```
"#;
        let (invalid, valid) = extract_core_style(content);
        assert_eq!(invalid.len(), 1);
        assert_eq!(valid.len(), 1);
        assert_eq!(invalid[0], "var x = 1;");
        assert_eq!(valid[0], "const x = 1;");
    }

    #[test]
    fn test_unicorn_style() {
        let content = r#"
## Fail

```js
if (x === 1) {}
else if (x === 2) {}
else if (x === 3) {}
```

## Pass

```js
switch (x) {
  case 1: break;
  case 2: break;
  case 3: break;
}
```
"#;
        let (invalid, valid) = extract_unicorn_style(content);
        assert_eq!(invalid.len(), 1);
        assert_eq!(valid.len(), 1);
        assert!(invalid[0].contains("if (x === 1)"));
        assert!(valid[0].contains("switch (x)"));
    }

    #[test]
    fn test_fallback_strategy() {
        let content = r#"
Some prose text here.

```javascript
// This should be treated as invalid
foo.bar();
```

More prose.

```js
// This should also be invalid
baz.qux();
```
"#;
        let (invalid, valid) = extract_fallback(content);
        // Fallback treats all code blocks as invalid
        assert_eq!(invalid.len(), 2);
        assert_eq!(valid.len(), 0);
        assert!(invalid[0].contains("foo.bar()"));
        assert!(invalid[1].contains("baz.qux()"));
    }

    #[test]
    fn test_detect_strategy_core() {
        let content_incorrect = "### Incorrect code\n\n```js\ncode\n```";
        assert!(matches!(detect_strategy(content_incorrect), MdParseStrategy::EslintCore));

        let content_examples = "#### Examples of incorrect code\n\n```js\ncode\n```";
        assert!(matches!(detect_strategy(content_examples), MdParseStrategy::EslintCore));
    }

    #[test]
    fn test_detect_strategy_unicorn() {
        let content_fail = "## Fail\n\n```js\ncode\n```";
        assert!(matches!(detect_strategy(content_fail), MdParseStrategy::UnicornStyle));

        let content_pass = "## Pass\n\n```js\ncode\n```";
        assert!(matches!(detect_strategy(content_pass), MdParseStrategy::UnicornStyle));
    }

    #[test]
    fn test_detect_strategy_fallback() {
        let content_generic = "Some text\n\n```js\ncode\n```\n\nMore text";
        assert!(matches!(detect_strategy(content_generic), MdParseStrategy::FallbackFirstInvalid));
    }

    #[test]
    fn test_code_block_extraction() {
        let content = r#"
Text before

```javascript
const x = 1;
```

```js
const y = 2;
```

```jsx
const z = 3;
```

Text after
"#;
        let (invalid, _) = extract_fallback(content);
        assert_eq!(invalid.len(), 3);
        assert!(invalid[0].contains("const x = 1;"));
        assert!(invalid[1].contains("const y = 2;"));
        assert!(invalid[2].contains("const z = 3;"));
    }

    #[test]
    fn test_multiple_code_blocks_core_style() {
        let content = r#"
### Incorrect code

```js
var a = 1;
```

```js
var b = 2;
```

### Correct code

```js
const a = 1;
```

```js
const b = 2;
```
"#;
        let (invalid, valid) = extract_core_style(content);
        assert_eq!(invalid.len(), 2);
        assert_eq!(valid.len(), 2);
    }

    #[test]
    fn test_quirk_security_flat_recommend() {
        let content = r#"
## detect-unsafe-regex

Some description.

```javascript
// Bad
const re = /x+x+y+/;
```

## another-rule

Different rule content.
"#;
        let tests = parse_flat_recommend_md(content, "detect-unsafe-regex");
        assert_eq!(tests.len(), 1);
        assert!(tests[0].code.contains("const re = /x+x+y+/;"));
        assert!(tests[0].is_invalid);
    }

    #[test]
    fn test_empty_content() {
        let (invalid, valid) = extract_tests("");
        assert_eq!(invalid.len(), 0);
        assert_eq!(valid.len(), 0);
    }

    #[test]
    fn test_no_code_blocks() {
        let content = "Just some text without any code blocks";
        let (invalid, valid) = extract_tests(content);
        assert_eq!(invalid.len(), 0);
        assert_eq!(valid.len(), 0);
    }
}
