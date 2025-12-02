fn find_vec_macro_end(code: &str, var_name: &str) -> Option<usize> {
    let search_str = format!("let {} = vec![", var_name);
    let start_idx = code.find(&search_str)?;
    let mut current_idx = start_idx + search_str.len();

    let mut depth = 1;
    let mut in_string = false;
    let mut in_char = false;
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut chars = code[current_idx..].char_indices().peekable();

    while let Some((idx, c)) = chars.next() {
        let abs_idx = current_idx + idx;

        if in_line_comment {
            if c == '\n' {
                in_line_comment = false;
            }
            continue;
        }

        if in_block_comment {
            if c == '*' {
                if let Some((_, '/')) = chars.peek() {
                    chars.next();
                    in_block_comment = false;
                }
            }
            continue;
        }

        if in_string {
            if c == '\\' {
                chars.next(); // Skip escaped char
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }

        if in_char {
            if c == '\\' {
                chars.next();
            } else if c == '\'' {
                in_char = false;
            }
            continue;
        }

        // Normal state
        match c {
            '/' => {
                if let Some((_, next_c)) = chars.peek() {
                    if *next_c == '/' {
                        in_line_comment = true;
                        chars.next();
                    } else if *next_c == '*' {
                        in_block_comment = true;
                        chars.next();
                    }
                }
            }
            '"' => in_string = true,
            '\'' => in_char = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(abs_idx);
                }
            }
            _ => {}
        }
    }

    None
}

fn main() {
    let code = r#"
    let pass = vec![
        // Comment with [ brackets ]
        "string with ] bracket",
        /* Block comment
           with ] bracket */
        "normal",
    ];
    "#;

    let end = find_vec_macro_end(code, "pass");
    println!("Found end at: {:?}", end);
    if let Some(idx) = end {
        println!("Char at end: '{}'", &code[idx..idx + 1]);
        println!("Content before end: '{}'", &code[idx - 10..idx]);
    }
}
