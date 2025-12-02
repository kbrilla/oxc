#!/usr/bin/env python3
"""
Comprehensive Rule Generator Test Comparison
Compares existing Rust tests against original JavaScript tests from ESLint plugins.
"""

import re
import subprocess
import json
from dataclasses import dataclass, asdict
from pathlib import Path
from typing import List, Dict, Tuple
import sys
from multiprocessing import Pool, cpu_count
from functools import partial

@dataclass
class RuleAnalysis:
    plugin: str
    rule_name: str
    has_rust_tests: bool
    rust_test_path: str
    js_test_url: str
    js_test_accessible: bool
    rust_test_count: int
    js_test_count: int  
    discrepancy: str
    needs_update: bool
    skipped_tests_detected: bool
    notes: str

class TestAnalyzer:
    def __init__(self):
        self.results: List[RuleAnalysis] = []
        
        # Plugin to test URL mapping
        self.plugin_test_urls = {
            "eslint": "https://raw.githubusercontent.com/eslint/eslint/main/tests/lib/rules/{}.js",
            "typescript": "https://raw.githubusercontent.com/typescript-eslint/typescript-eslint/main/packages/eslint-plugin/tests/rules/{}.test.ts",
            "unicorn": "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/main/test/{}.js",
            "react": "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-react/master/tests/lib/rules/{}.js",
            "jest": "https://raw.githubusercontent.com/jest-community/eslint-plugin-jest/main/src/rules/__tests__/{}.test.ts",
            "import": "https://raw.githubusercontent.com/import-js/eslint-plugin-import/main/tests/src/rules/{}.js",
            "jsdoc": "https://raw.githubusercontent.com/gajus/eslint-plugin-jsdoc/main/test/rules/assertions/{}.js",
            "jsx_a11y": "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-jsx-a11y/main/__tests__/src/rules/{}-test.js",
            "nextjs": "https://raw.githubusercontent.com/vercel/next.js/canary/test/unit/eslint-plugin-next/{}.test.ts",
            "node": "https://raw.githubusercontent.com/eslint-community/eslint-plugin-n/master/tests/lib/rules/{}.js",
            "promise": "https://raw.githubusercontent.com/eslint-community/eslint-plugin-promise/main/__tests__/{}.js",
            "vitest": "https://raw.githubusercontent.com/veritem/eslint-plugin-vitest/main/tests/{}.test.ts",
            "react_perf": "https://raw.githubusercontent.com/cvazac/eslint-plugin-react-perf/master/tests/lib/rules/{}.js",
            "vue": "https://raw.githubusercontent.com/vuejs/eslint-plugin-vue/master/tests/lib/rules/{}.js",
        }
    
    def count_tests_in_rust_file(self, file_path: str) -> int:
        """Count test cases in Rust test file"""
        try:
            with open(file_path, 'r') as f:
                content = f.read()
            
            count = 0
            # Find pass/fail vectors
            # Use DOTALL to match across newlines
            # Handle 'let mut pass', 'let pass_vitest', etc.
            matches = re.finditer(r'let (?:mut\s+)?(?:pass|fail|fix)(?:_\w+)? = vec!\[(.*?)\];', content, re.DOTALL)
            found_vectors = False
            
            for match in matches:
                found_vectors = True
                inner = match.group(1).strip()
                if not inner:
                    continue
                
                # Heuristic: count items
                # If it contains tuples like (..., None), count them
                if re.search(r'\),\s*$', inner, re.MULTILINE) or re.search(r'\)\s*$', inner):
                    # Count closing parentheses that look like end of tuple
                    # This handles (code, None), and (code, None, None) etc.
                    c = len(re.findall(r'\)(?:,)?\s*$', inner, re.MULTILINE))
                    # Or count occurrences of "),"
                    c2 = inner.count('),')
                    count += max(c, c2)
                else:
                    # Assume simple strings separated by commas
                    # Count lines that look like string literals
                    c = len(re.findall(r'^\s*(?:r#)?".*",?$', inner, re.MULTILINE))
                    if c == 0:
                        # Fallback: count commas
                        c = inner.count(',') + 1
                    count += c
            
            if not found_vectors or count == 0:
                # Fallback to original regex if vectors not found or empty (maybe macro used differently)
                pass_count = len(re.findall(r'"[^"]*",\s*None', content))
                fail_count = len(re.findall(r'"[^"]*",\s*Some\(', content))
                count = pass_count + fail_count
                
            return count
        except Exception as e:
            print(f"Error counting tests in {file_path}: {e}")
            return 0
    
    def count_tests_in_js(self, content: str) -> int:
        """Estimate test count in JavaScript file"""
        valid = len(re.findall(r'valid:\s*\[', content))
        invalid = len(re.findall(r'invalid:\s*\[', content))
        # Rough count - look for test objects
        objects = len(re.findall(r'\{\s*code:', content))
        strings = len(re.findall(r'(\'[^\']*\'|"[^"]*"|`[^`]*`),\s*$', content, re.MULTILINE))
        return max(objects, strings, valid + invalid)
    
    def check_js_url_accessible(self, url: str) -> tuple[bool, str]:
        """Check if JS test file is accessible"""
        try:
            result = subprocess.run(
                ['curl', '-s', '-o', '/dev/null', '-w', '%{http_code}', url],
                capture_output=True,
                text=True,
                timeout=10
            )
            status = result.stdout.strip()
            return status == "200", status
        except:
            return False, "error"
    
    def get_js_test_content(self, url: str) -> str:
        """Fetch JS test content"""
        try:
            result = subprocess.run(
                ['curl', '-s', url],
                capture_output=True,
                text=True,
                timeout=15
            )
            return result.stdout if result.returncode == 0 else ""
        except:
            return ""
    
    def to_camel_case(self, snake_str: str) -> str:
        components = snake_str.split('_')
        return components[0] + ''.join(x.title() for x in components[1:])

    def analyze_rule(self, plugin: str, rule_name: str) -> RuleAnalysis:
        """Analyze a single rule's tests"""
        # Find Rust test file
        rust_test_path = f"crates/oxc_linter/src/rules/{plugin}/{rule_name}.rs"
        has_rust = Path(rust_test_path).exists()
        
        # Get JS test URL
        js_rule_name = rule_name.replace('_', '-')
        
        if plugin == "jsdoc":
            js_rule_name = self.to_camel_case(rule_name)
            
        js_url = self.plugin_test_urls.get(plugin, "").format(js_rule_name)
        
        # Check accessibility
        js_accessible, status = self.check_js_url_accessible(js_url)
        
        # Count tests
        rust_count = self.count_tests_in_rust_file(rust_test_path) if has_rust else 0
        js_count = 0
        
        if js_accessible:
            js_content = self.get_js_test_content(js_url)
            js_count = self.count_tests_in_js(js_content)
        
        # Determine discrepancy
        discrepancy = ""
        needs_update = False
        
        if not has_rust:
            discrepancy = "No Rust tests found"
        elif not js_accessible:
            discrepancy = f"JS tests not accessible (HTTP {status})"
        elif rust_count == 0:
            discrepancy = "Rust test file exists but contains no tests"
            needs_update = True
        elif abs(rust_count - js_count) > js_count * 0.2:  # 20% difference threshold
            discrepancy = f"Test count mismatch: Rust={rust_count}, JS={js_count}"
            needs_update = True
        
        return RuleAnalysis(
            plugin=plugin,
            rule_name=rule_name,
            has_rust_tests=has_rust,
            rust_test_path=rust_test_path,
            js_test_url=js_url,
            js_test_accessible=js_accessible,
            rust_test_count=rust_count,
            js_test_count=js_count,
            discrepancy=discrepancy,
            needs_update=needs_update,
            skipped_tests_detected=False,
            notes=""
        )
    
    def generate_report(self, output_file: str):
        """Generate markdown report"""
        with open(output_file, 'w') as f:
            f.write("# Comprehensive Rule Test Comparison Report\n\n")
            f.write(f"**Total Rules Analyzed**: {len(self.results)}\n\n")
            
            # Stats
            needs_update = sum(1 for r in self.results if r.needs_update)
            no_rust = sum(1 for r in self.results if not r.has_rust_tests)
            no_js = sum(1 for r in self.results if not r.js_test_accessible)
            
            f.write(f"## Summary\n\n")
            f.write(f"- Rules needing updates: {needs_update}\n")
            f.write(f"- Rules without Rust tests: {no_rust}\n")
            f.write(f"- Rules without accessible JS tests: {no_js}\n\n")
            
            # Group by plugin
            by_plugin: Dict[str, List[RuleAnalysis]] = {}
            for r in self.results:
                by_plugin.setdefault(r.plugin, []).append(r)
            
            for plugin, rules in sorted(by_plugin.items()):
                f.write(f"## {plugin.upper()} Plugin\n\n")
                f.write(f"Total rules: {len(rules)}\n\n")
                
                for rule in sorted(rules, key=lambda x: x.rule_name):
                    status = "✅" if not rule.discrepancy else "⚠️" if rule.needs_update else "ℹ️"
                    f.write(f"### {status} `{rule.rule_name}`\n\n")
                    
                    if rule.discrepancy:
                        f.write(f"**Issue**: {rule.discrepancy}\n\n")
                    
                    f.write(f"- Rust tests: {rule.rust_test_count}\n")
                    f.write(f"- JS tests: {rule.js_test_count if rule.js_test_accessible else 'N/A'}\n")
                    f.write(f"- [View JS tests]({rule.js_test_url})\n\n")

def analyze_single_rule(args):
    """Worker function for parallel processing"""
    plugin, rule, i, total = args
    analyzer = TestAnalyzer()
    analysis = analyzer.analyze_rule(plugin, rule)
    return (i, total, plugin, rule, analysis)

def main():
    print("=== Comprehensive Rule Test Comparison ===\n")
    
    # Get all rules
    result = subprocess.run(
        ["find", "crates/oxc_linter/src/rules", "-name", "*.rs", "-type", "f"],
        capture_output=True,
        text=True
    )
    
    all_files = [
        line for line in result.stdout.strip().split('\n')
        if '/mod.rs' not in line and 'return_checker' not in line
    ]
    
    rules = []
    for filepath in all_files:
        match = re.search(r'/rules/([^/]+)/([^/]+)\.rs$', filepath)
        if match:
            plugin, rule = match.groups()
            if plugin == "oxc":
                continue
            rules.append((plugin, rule))
    
    print(f"Found {len(rules)} rules to analyze\n")
    
    # Determine number of workers
    num_workers = min(cpu_count(), 8)  # Cap at 8 to avoid overwhelming system
    print(f"Using {num_workers} parallel workers\n")
    
    # Prepare arguments for parallel processing
    args_list = [(plugin, rule, i, len(rules)) for i, (plugin, rule) in enumerate(rules, 1)]
    
    results = []
    completed = 0
    
    # Use multiprocessing Pool for parallel execution
    with Pool(processes=num_workers) as pool:
        for i, total, plugin, rule, analysis in pool.imap_unordered(analyze_single_rule, args_list):
            results.append(analysis)
            completed += 1
            
            # Print progress every 10 rules or at milestones
            if completed % 10 == 0 or completed in [50, 100, 150, 200, 250, 300, 400, 500]:
                print(f"Progress: {completed}/{total} completed ({completed*100//total}%)")
                sys.stdout.flush()
    
    print(f"\nAll {len(results)} rules analyzed!\n")
    
    # Generate report
    analyzer = TestAnalyzer()
    analyzer.results = results
    
    report_file = "generator_test_comparison_report.md"
    analyzer.generate_report(report_file)
    
    # Save JSON for further processing
    json_file = "generator_test_comparison.json"
    with open(json_file, 'w') as f:
        json.dump([asdict(r) for r in analyzer.results], f, indent=2)
    
    print(f"=== Analysis Complete ===")
    print(f"Report: {report_file}")
    print(f"Data: {json_file}")
    
    # Print quick summary
    needs_update = sum(1 for r in analyzer.results if r.needs_update)
    print(f"\nRules needing attention: {needs_update}/{len(rules)}")

if __name__ == "__main__":
    main()
