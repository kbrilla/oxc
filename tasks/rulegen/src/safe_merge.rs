use quote::ToTokens;
use std::collections::HashSet;
use syn::{Expr, Item, Macro, Stmt};

pub fn parse_existing_tests(code: &str) -> Option<(Vec<String>, Vec<String>, Vec<String>)> {
    let file = syn::parse_file(code).ok()?;

    let mut pass_cases = Vec::new();
    let mut fail_cases = Vec::new();
    let mut fix_cases = Vec::new();

    for item in file.items {
        if let Item::Fn(func) = item {
            if func.sig.ident.to_string() == "test" {
                for stmt in func.block.stmts {
                    if let Stmt::Local(local) = stmt {
                        if let Some(init) = local.init {
                            // Check variable name (pass or fail or fix)
                            let mut var_name = String::new();
                            if let syn::Pat::Ident(pat_ident) = local.pat {
                                var_name = pat_ident.ident.to_string();
                            }

                            if var_name == "pass" || var_name == "fail" || var_name == "fix" {
                                if let Expr::Macro(mac) = *init.expr {
                                    if mac.mac.path.is_ident("vec") {
                                        let cases = parse_vec_macro(mac.mac);
                                        if var_name == "pass" {
                                            pass_cases = cases;
                                        } else if var_name == "fail" {
                                            fail_cases = cases;
                                        } else {
                                            fix_cases = cases;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Some((pass_cases, fail_cases, fix_cases))
}

fn parse_vec_macro(mac: Macro) -> Vec<String> {
    let mut cases = Vec::new();
    // Parse the tokens inside vec![...] as a comma-separated list of expressions
    // This is a bit simplified; robust parsing would use syn::parse::Parser
    // But for now, let's try to parse as Punctuated<Expr, Token![,]>

    use syn::Token;
    use syn::parse::Parser;
    use syn::punctuated::Punctuated;

    let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
    if let Ok(exprs) = parser.parse2(mac.tokens) {
        for expr in exprs {
            // Convert expression back to string, preserving formatting as much as possible
            let s = quote::quote!(#expr).to_string();
            // Normalize to 2-tuple format
            let normalized = normalize_test_tuple(&s);
            cases.push(normalized);
        }
    }

    cases
}

/// Normalize a test tuple to ensure consistent 2-tuple format for pass/fail tests
/// Transforms:
/// - `("code", config)` -> `("code", config)` (unchanged)
/// - `("code", config, env)` -> `("code", config)` (drops env)
/// - `"code"` -> `("code", None)` (wraps string)
fn normalize_test_tuple(test_str: &str) -> String {
    // Try to parse as a tuple expression
    if let Ok(expr) = syn::parse_str::<Expr>(test_str) {
        match expr {
            Expr::Tuple(tuple) => {
                match tuple.elems.len() {
                    2 => {
                        // Already 2-tuple, return as-is
                        test_str.to_string()
                    }
                    3 => {
                        // 3-tuple, extract first two elements
                        let first = &tuple.elems[0];
                        let second = &tuple.elems[1];
                        format!("({}, {})", quote::quote!(#first), quote::quote!(#second))
                    }
                    _ => {
                        // Unexpected tuple size, return as-is
                        test_str.to_string()
                    }
                }
            }
            // If it's not a tuple, decide whether to wrap.
            // - If it's a bare string literal, wrap as `("...", None)`
            // - If it's a function call, macro invocation, identifier, etc., preserve as-is
            other => {
                match other {
                    Expr::Lit(lit) => {
                        if let syn::Lit::Str(_) = &lit.lit {
                            // Wrap string literals
                            format!("({}, None)", test_str)
                        } else {
                            // Other literal types (numbers, bools) - keep as-is
                            test_str.to_string()
                        }
                    }
                    // Preserve calls, macros, paths, blocks, etc.
                    _ => test_str.to_string(),
                }
            }
        }
    } else {
        // Parsing failed, return as-is
        test_str.to_string()
    }
}

pub fn merge_tests(existing: Vec<String>, new: Vec<String>) -> Vec<String> {
    let mut merged = existing.clone();
    let existing_set: HashSet<String> = existing.into_iter().map(|s| normalize_code(&s)).collect();

    for case in new {
        if !existing_set.contains(&normalize_code(&case)) {
            merged.push(case);
        }
    }

    merged
}

// Normalize code string for comparison (remove whitespace, etc)
fn normalize_code(s: &str) -> String {
    s.replace(|c: char| c.is_whitespace(), "")
}

pub fn parse_raw_cases(content: &str) -> Vec<String> {
    if content.trim().is_empty() {
        return Vec::new();
    }

    // Wrap in a dummy macro to parse
    let code = format!("vec![{}]", content);
    if let Ok(expr) = syn::parse_str::<Expr>(&code) {
        if let Expr::Macro(mac) = expr {
            return parse_vec_macro(mac.mac);
        }
    }

    // Fallback: return as single string if parsing fails (shouldn't happen with valid code)
    vec![content.to_string()]
}
