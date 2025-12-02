use quote::ToTokens;
use syn::{Expr, Item, Stmt};

fn main() {
    let code = r#"
fn test() {
    let pass = vec![
        // Comment 1
        "test1",
        /* Comment 2 */
        "test2",
    ];
}
"#;

    let file = syn::parse_file(code).unwrap();

    for item in file.items {
        if let Item::Fn(func) = item {
            for stmt in func.block.stmts {
                if let Stmt::Local(local) = stmt {
                    if let Some(init) = local.init {
                        if let Expr::Macro(mac) = *init.expr {
                            let span = mac.mac.tokens.span(); // This might be the tokens span, not the macro span
                            // We need the span of the whole macro invocation including `vec![ ... ]`
                            // syn::Expr::Macro has a span, but does it cover the whole thing?

                            // Let's try to find the span of the macro
                            // In a real file, we'd use the span of the Expr::Macro
                        }
                    }
                }
            }
        }
    }

    println!("Parsed successfully");
}
