import re

def count_tests_in_rust_file(file_path: str) -> int:
    try:
        with open(file_path, 'r') as f:
            content = f.read()
        
        count = 0
        matches = re.finditer(r'let (?:mut\s+)?(?:pass|fail|fix)(?:_\w+)? = vec!\[(.*?)\];', content, re.DOTALL)
        found_vectors = False
        
        for match in matches:
            found_vectors = True
            inner = match.group(1).strip()
            if not inner:
                continue
            
            if re.search(r'\),\s*$', inner, re.MULTILINE) or re.search(r'\)\s*$', inner):
                c = len(re.findall(r'\)(?:,)?\s*$', inner, re.MULTILINE))
                c2 = inner.count('),')
                count += max(c, c2)
            else:
                c = len(re.findall(r'^\s*(?:r#)?".*",?$', inner, re.MULTILINE))
                if c == 0:
                    c = inner.count(',') + 1
                count += c
        
        if not found_vectors or count == 0:
            pass_count = len(re.findall(r'"[^"]*",\s*None', content))
            fail_count = len(re.findall(r'"[^"]*",\s*Some\(', content))
            count = pass_count + fail_count
            
        return count
    except Exception as e:
        print(f"Error: {e}")
        return 0

print(f"Count: {count_tests_in_rust_file('crates/oxc_linter/src/rules/typescript/no_wrapper_object_types.rs')}")
print(f"Count prefer_switch: {count_tests_in_rust_file('crates/oxc_linter/src/rules/unicorn/prefer_switch.rs')}")
