use std::borrow::Cow;

use lazy_regex::{Captures, regex};

/// Convert a javascript object literal to JSON by wrapping the property keys in double quote,
/// and convert the single quote to a double quote.
pub fn convert_config_to_json_literal(object: &str) -> String {
    let ident_matcher = regex!(r"(?P<ident>[[:alpha:]]\w*\s*):");

    let after_ident = ident_matcher.replace_all(object, |capture: &Captures| {
        let ident = &capture["ident"];
        Cow::Owned(format!(r#""{ident}":"#))
    });
    let comment_matcher = regex!("//.*?\n");
    comment_matcher
        .replace_all(&after_ident, "")
        .replace('\'', "\"")
        .replace(['\n', '\t'], " ")
        .replace("  ", " ")
        .replace("  ", " ")
}

/// Translate ESLint `languageOptions.globals` to oxlint config format.
/// Returns `Some((env_config, remaining_language_options))` if globals can be translated,
/// or `None` if the languageOptions should just be commented out.
///
/// Examples:
/// - `{ globals: globals.browser }` → `{"env": {"browser": true}}`
/// - `{ globals: globals.node }` → `{"env": {"node": true}}`
/// - `{ globals: { execScript: false } }` → `{"globals": {"execScript": false}}`
/// - `{ ecmaVersion: 6, globals: globals.browser }` → `{"env": {"browser": true}}`
pub fn translate_globals_to_oxlint_config(language_options: &str) -> Option<String> {
    // Check for globals.browser
    if language_options.contains("globals.browser") {
        return Some(r#"{"env": {"browser": true}}"#.to_string());
    }

    // Check for globals.node
    if language_options.contains("globals.node") {
        return Some(r#"{"env": {"node": true}}"#.to_string());
    }

    // Check for custom globals object like { globals: { execScript: false } } or { globals: { Number: "off" } }
    let globals_obj_matcher = regex!(r#"globals\s*:\s*\{([^}]+)\}"#);
    if let Some(caps) = globals_obj_matcher.captures(language_options) {
        let globals_content = &caps[1];
        // Convert the content to proper JSON format
        let converted = convert_config_to_json_literal(&format!("{{{globals_content}}}"));
        return Some(format!(r#"{{"globals": {converted}}}"#));
    }

    None
}

/// Check languageOptions/parserOptions for `sourceType` and `jsx` to return appropriate filename extension.
///
/// Logic:
/// 1. `sourceType: "commonjs"` OR `sourceType: "script"` -> `Some("foo.cjs")` (Forces Script/Sloppy Mode)
/// 2. `sourceType: "module"` -> `Some("foo.mjs")` (Forces Module/Strict Mode)
/// 3. `jsx: false` -> `Some("foo.js")` (Disables JSX, implies Module/Strict in oxc default)
/// 4. Otherwise -> `None` (Defaults to `.tsx` in Rust Tester)
pub fn get_filename_from_config(config: &str) -> Result<Option<&'static str>, &'static str> {
    let has_jsx_true = config.contains("jsx")
        && (config.contains("\"jsx\": true")
            || config.contains("'jsx': true")
            || config.contains("jsx: true"));

    let has_jsx_false = config.contains("jsx")
        && (config.contains("\"jsx\": false")
            || config.contains("'jsx': false")
            || config.contains("jsx: false"));

    // Check for sourceType
    if config.contains("sourceType") {
        if config.contains("\"commonjs\"")
            || config.contains("'commonjs'")
            || config.contains("\"script\"")
            || config.contains("'script'")
        {
            // Force Script/Sloppy Mode.
            // .cjs implies Script mode and NO JSX in Oxc.
            if has_jsx_true {
                return Err("oxlint .cjs (CommonJS/Script) does not support JSX");
            }
            return Ok(Some("foo.cjs"));
        }
        if config.contains("\"module\"") || config.contains("'module'") {
            // Force Module/Strict Mode.
            // If JSX is explicitly enabled, we cannot use .mjs (which disables JSX).
            // We should fall back to default (None -> .tsx) which supports both Module and JSX.
            if has_jsx_true {
                return Ok(None);
            }
            return Ok(Some("foo.mjs"));
        }
    }

    // Check for explicit jsx: false (to disable JSX parsing)
    if has_jsx_false {
        return Ok(Some("foo.js"));
    }

    Ok(None)
}

/// Check if the explicit filename is compatible with the configuration.
pub fn check_filename_compatibility(filename: &str, config: &str) -> Result<(), &'static str> {
    let filename_is_cjs = filename.ends_with(".cjs");
    let filename_is_mjs = filename.ends_with(".mjs");
    let filename_is_js = filename.ends_with(".js");
    let filename_is_ts = filename.ends_with(".ts");
    let _filename_is_tsx = filename.ends_with(".tsx");
    let _filename_is_jsx = filename.ends_with(".jsx");

    let has_jsx_true = config.contains("jsx")
        && (config.contains("\"jsx\": true")
            || config.contains("'jsx': true")
            || config.contains("jsx: true"));
    let _has_jsx_false = config.contains("jsx")
        && (config.contains("\"jsx\": false")
            || config.contains("'jsx': false")
            || config.contains("jsx: false"));

    // Check sourceType
    if config.contains("sourceType") {
        if config.contains("\"commonjs\"") || config.contains("'commonjs'") {
            if !filename_is_cjs {
                return Err(
                    "sourceType: commonjs requires .cjs extension (Oxc treats .js as Module)",
                );
            }
        }
        if config.contains("\"script\"") || config.contains("'script'") {
            if !filename_is_cjs {
                return Err(
                    "sourceType: script requires .cjs extension (Oxc treats .js as Module)",
                );
            }
        }
        if config.contains("\"module\"") || config.contains("'module'") {
            // Requires Module/Strict Mode
            if filename_is_cjs {
                return Err(
                    "sourceType: module requires a module extension (.mjs/.js/.ts/.tsx), found .cjs",
                );
            }
        }
    }

    // Check JSX
    if has_jsx_true {
        // Requires JSX support
        // .js, .mjs, .cjs do NOT support JSX in Oxc.
        if filename_is_js || filename_is_mjs || filename_is_cjs {
            return Err("jsx: true requires .jsx/.tsx extension, found non-JSX extension");
        }
        // .ts does not support JSX either? In Oxc .ts parses with TiS syntax, .tsx with TSX.
        // Usually .ts does not allow JSX elements.
        if filename_is_ts {
            return Err("jsx: true requires .tsx extension, found .ts");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_filename_from_config() {
        // sourceType precedence
        assert_eq!(
            get_filename_from_config(r#"{ "sourceType": "commonjs" }"#),
            Ok(Some("foo.cjs"))
        );
        assert_eq!(get_filename_from_config(r#"{ "sourceType": "script" }"#), Ok(Some("foo.cjs")));
        assert_eq!(get_filename_from_config(r#"{ "sourceType": "module" }"#), Ok(Some("foo.mjs")));

        // jsx: false handling
        assert_eq!(get_filename_from_config(r#"{ "jsx": false }"#), Ok(Some("foo.js")));
        assert_eq!(
            get_filename_from_config(r#"{ "parserOptions": { "jsx": false } }"#),
            Ok(Some("foo.js"))
        );

        // Combination: sourceType > jsx: false (should respect sourceType extension)
        assert_eq!(
            get_filename_from_config(
                r#"{ "sourceType": "module", "ecmaFeatures": { "jsx": false } }"#
            ),
            Ok(Some("foo.mjs"))
        );
        assert_eq!(
            get_filename_from_config(
                r#"{ "sourceType": "commonjs", "ecmaFeatures": { "jsx": false } }"#
            ),
            Ok(Some("foo.cjs"))
        );

        // Combination: sourceType: module + jsx: true => Should be None (to allow JSX)
        assert_eq!(
            get_filename_from_config(
                r#"{ "sourceType": "module", "ecmaFeatures": { "jsx": true } }"#
            ),
            Ok(None)
        );

        // Combination: sourceType: commonjs + jsx: true => Error!
        assert_eq!(
            get_filename_from_config(
                r#"{ "sourceType": "commonjs", "ecmaFeatures": { "jsx": true } }"#
            ),
            Err("oxlint .cjs (CommonJS/Script) does not support JSX")
        );

        // Normal cases (defaults)
        assert_eq!(get_filename_from_config(r#"{ "jsx": true }"#), Ok(None));
        assert_eq!(get_filename_from_config(r#"{}"#), Ok(None));
    }

    #[test]
    fn test_translate_globals() {
        assert_eq!(
            translate_globals_to_oxlint_config("globals.browser"),
            Some(r#"{"env": {"browser": true}}"#.to_string())
        );
        assert_eq!(
            translate_globals_to_oxlint_config("globals.node"),
            Some(r#"{"env": {"node": true}}"#.to_string())
        );
        assert_eq!(
            translate_globals_to_oxlint_config(r#"{ globals: { foo: "readonly" } }"#),
            Some(r#"{"globals": { "foo": "readonly" }}"#.to_string())
        );
    }

    #[test]
    fn test_check_filename_compatibility() {
        // Valid Cases
        assert_eq!(
            check_filename_compatibility("foo.cjs", r#"{ "sourceType": "commonjs" }"#),
            Ok(())
        );
        assert_eq!(
            check_filename_compatibility("foo.mjs", r#"{ "sourceType": "module" }"#),
            Ok(())
        );
        assert_eq!(
            check_filename_compatibility(
                "foo.tsx",
                r#"{ "sourceType": "module", "ecmaFeatures": { "jsx": true } }"#
            ),
            Ok(())
        );
        assert_eq!(
            check_filename_compatibility(
                "foo.js",
                r#"{ "sourceType": "module", "ecmaFeatures": { "jsx": false } }"#
            ),
            Ok(())
        );

        // Conflict: CommonJS required but .js/.mjs provided
        assert_eq!(
            check_filename_compatibility("foo.js", r#"{ "sourceType": "commonjs" }"#),
            Err("sourceType: commonjs requires .cjs extension (Oxc treats .js as Module)")
        );
        assert_eq!(
            check_filename_compatibility("foo.js", r#"{ "sourceType": "script" }"#),
            Err("sourceType: script requires .cjs extension (Oxc treats .js as Module)")
        );

        // Conflict: Module required but .cjs provided
        assert!(check_filename_compatibility("foo.cjs", r#"{ "sourceType": "module" }"#).is_err());

        // Conflict: JSX required but .js/.mjs/.cjs provided
        assert!(
            check_filename_compatibility("foo.js", r#"{ "ecmaFeatures": { "jsx": true } }"#)
                .is_err()
        );
        assert!(
            check_filename_compatibility("foo.mjs", r#"{ "ecmaFeatures": { "jsx": true } }"#)
                .is_err()
        );
        assert!(
            check_filename_compatibility("foo.cjs", r#"{ "ecmaFeatures": { "jsx": true } }"#)
                .is_err()
        );

        // .ts usually doesn't allow JSX elements
        assert!(
            check_filename_compatibility("foo.ts", r#"{ "ecmaFeatures": { "jsx": true } }"#)
                .is_err()
        );
    }
}
