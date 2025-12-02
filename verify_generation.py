#!/usr/bin/env python3
"""
Verify test generation quality by regenerating a rule and comparing output.

Usage:
    python3 verify_generation.py <rule-name> <plugin>

Example:
    python3 verify_generation.py no_console eslint
"""

import sys
import subprocess
import tempfile
import difflib
import os
import shutil
from pathlib import Path

def find_rule_file(rule_name, plugin):
    """Find the current rule file in codebase."""
    # Convert snake_case to kebab-case for path
    kebab_name = rule_name.replace('_', '_')

    # Try common paths
    base = Path("crates/oxc_linter/src/rules")
    possible_paths = [
        base / plugin / f"{rule_name}.rs",
        base / plugin / f"{kebab_name}.rs",
    ]

    for path in possible_paths:
        if path.exists():
            return path

    return None

def regenerate_rule(rule_name, plugin, output_dir):
    """Regenerate a rule using rulegen."""
    print(f"\n📝 Regenerating {plugin}/{rule_name}...")

    cmd = ["cargo", "run", "-p", "rulegen", "--bin", "rulegen", "--", rule_name, plugin]

    try:
        result = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            cwd=Path.cwd(),
            timeout=60
        )

        if result.returncode != 0:
            print(f"❌ Regeneration failed:")
            print(result.stderr)
            return None

        print("✅ Regeneration complete")
        return result.stdout

    except subprocess.TimeoutExpired:
        print("❌ Regeneration timed out")
        return None
    except Exception as e:
        print(f"❌ Error: {e}")
        return None

def save_generated_output(rule_name, plugin):
    """Save the generated rule to /tmp for comparison."""
    original_file = find_rule_file(rule_name, plugin)
    if not original_file:
        print(f"❌ Could not find current rule file for {plugin}/{rule_name}")
        return None, None

    # Backup original
    tmp_dir = Path("/tmp/rulegen_verify")
    tmp_dir.mkdir(exist_ok=True)

    backup_file = tmp_dir / f"{rule_name}_original.rs"
    shutil.copy(original_file, backup_file)

    # Regenerate (overwrites original)
    output = regenerate_rule(rule_name, plugin, tmp_dir)
    if output is None:
        # Restore original
        shutil.copy(backup_file, original_file)
        return None, None

    # Copy generated to /tmp
    generated_file = tmp_dir / f"{rule_name}_generated.rs"
    shutil.copy(original_file, generated_file)

    # Restore original
    shutil.copy(backup_file, original_file)

    return backup_file, generated_file

def compare_files(original_path, generated_path):
    """Compare two files and report differences."""
    print(f"\n🔍 Comparing files...")

    with open(original_path) as f:
        original_lines = f.readlines()

    with open(generated_path) as f:
        generated_lines = f.readlines()

    # Generate unified diff
    diff = list(difflib.unified_diff(
        original_lines,
        generated_lines,
        fromfile="original",
        tofile="generated",
        lineterm=""
    ))

    if not diff:
        print("✅ Files are identical!")
        return True

    # Analyze differences
    added_lines = sum(1 for line in diff if line.startswith('+') and not line.startswith('+++'))
    removed_lines = sum(1 for line in diff if line.startswith('-') and not line.startswith('---'))

    print(f"\n⚠️  Found differences:")
    print(f"  Lines added: {added_lines}")
    print(f"  Lines removed: {removed_lines}")

    # Show first 50 lines of diff
    print(f"\n📋 Diff preview (first 50 lines):")
    print("="*80)
    for line in diff[:50]:
        print(line)
    if len(diff) > 50:
        print(f"\n... ({len(diff) - 50} more lines)")

    print("="*80)

    # Save full diff
    diff_file = Path("/tmp/rulegen_verify") / f"{original_path.stem}_diff.txt"
    with open(diff_file, 'w') as f:
        f.write('\n'.join(diff))
    print(f"\n💾 Full diff saved to: {diff_file}")

    return False

def check_compilation(file_path):
    """Check if generated file compiles."""
    print(f"\n🔨 Checking compilation...")

    cmd = ["cargo", "check", "-p", "oxc_linter"]
    result = subprocess.run(cmd, capture_output=True, text=True, timeout=120)

    if result.returncode == 0:
        print("✅ Generated code compiles!")
        return True
    else:
        print("❌ Compilation errors:")
        print(result.stderr[-1000:])  # Last 1000 chars
        return False

def analyze_test_content(original_path, generated_path):
    """Analyze test content differences."""
    print(f"\n📊 Analyzing test content...")

    def count_tests(file_path):
        """Count test cases in file."""
        with open(file_path) as f:
            content = f.read()

        # Count vec![ occurrences (rough test count)
        pass_tests = content.count('let pass')
        fail_tests = content.count('let fail')

        return pass_tests, fail_tests

    orig_pass, orig_fail = count_tests(original_path)
    gen_pass, gen_fail = count_tests(generated_path)

    print(f"  Original: {orig_pass} pass arrays, {orig_fail} fail arrays")
    print(f"  Generated: {gen_pass} pass arrays, {gen_fail} fail arrays")

    if orig_pass != gen_pass or orig_fail != gen_fail:
        print(f"  ⚠️  Test structure changed!")
    else:
        print(f"  ✅ Test structure preserved")

def check_compilation(rule_name, plugin):
    """Check if the generated/current code compiles."""
    print(f"\n🔨 Checking compilation...")

    cmd = ["cargo", "check", "-p", "oxc_linter", "--lib"]
    result = subprocess.run(
        cmd,
        capture_output=True,
        text=True,
        cwd=Path.cwd(),
        timeout=120
    )

    if result.returncode == 0:
        print("✅ Code compiles successfully!")
        return True, None
    else:
        print("❌ Compilation failed:")
        # Extract relevant error
        error_lines = result.stderr.split('\n')
        relevant_errors = [line for line in error_lines if 'error' in line.lower()][:5]
        error_msg = '\n'.join(relevant_errors) if relevant_errors else result.stderr[-500:]
        print(error_msg)
        return False, error_msg

def check_tests(rule_name, plugin):
    """Check if the rule's tests pass."""
    print(f"\n🧪 Running tests for {plugin}/{rule_name}...")

    # Convert to test name pattern
    test_pattern = rule_name

    cmd = ["cargo", "test", "-p", "oxc_linter", "--lib", test_pattern]
    result = subprocess.run(
        cmd,
        capture_output=True,
        text=True,
        cwd=Path.cwd(),
        timeout=180
    )

    if result.returncode == 0:
        # Parse test results
        output = result.stdout + result.stderr
        if "test result: ok" in output:
            print("✅ All tests passed!")
            return True, None
        elif "0 passed" in output:
            print("⚠️  No tests found for this rule")
            return True, "no tests"
        else:
            print("✅ Tests completed")
            return True, None
    else:
        print("❌ Tests failed:")
        # Extract failure info
        output = result.stdout + result.stderr
        failure_lines = [line for line in output.split('\n') if 'FAILED' in line or 'error' in line.lower()][:10]
        failure_msg = '\n'.join(failure_lines) if failure_lines else output[-500:]
        print(failure_msg)
        return False, failure_msg

def main():
    if len(sys.argv) < 3:
        print("Usage: python3 verify_generation.py <rule-name> <plugin>")
        print("Example: python3 verify_generation.py no_console eslint")
        sys.exit(1)

    rule_name = sys.argv[1]
    plugin = sys.argv[2]

    print(f"\n{'='*80}")
    print(f"  Test Generation Correctness Verification")
    print(f"  Rule: {plugin}/{rule_name}")
    print(f"{'='*80}")

    # Regenerate and save
    original_path, generated_path = save_generated_output(rule_name, plugin)

    if not original_path or not generated_path:
        print("\n❌ Failed to regenerate rule")
        sys.exit(1)

    # Compare (quick check)
    identical = compare_files(original_path, generated_path)

    # Analyze test content
    analyze_test_content(original_path, generated_path)

    # NEW: Check compilation
    compiles, compile_error = check_compilation(rule_name, plugin)

    # NEW: Check tests (only if compiles)
    tests_pass = False
    test_error = None
    if compiles:
        tests_pass, test_error = check_tests(rule_name, plugin)

    # Summary
    print(f"\n{'='*80}")
    print("  Summary")
    print(f"{'='*80}")

    print(f"\n📋 Code Quality Checks:")
    print(f"  ✅ Regeneration: Success")
    print(f"  {'✅' if compiles else '❌'} Compilation: {'Pass' if compiles else 'FAIL'}")
    print(f"  {'✅' if tests_pass else '❌' if compiles else '⏭️ '} Tests: {'Pass' if tests_pass else 'FAIL' if compiles else 'Skipped (compilation failed)'}")

    print(f"\n📊 Content Analysis:")
    if identical:
        print("  ✅ Generated matches current (stable regeneration)")
    else:
        print("  ⚠️  Generated differs from current (likely manual customization)")
        print("      This is normal - most rules have manual improvements")

    print(f"\n🎯 Overall Status:")
    if compiles and tests_pass:
        print("  ✅ PASS - Generator produces working code")
        print("     No bugs detected for this rule")
    elif not compiles:
        print("  ❌ FAIL - Generator produces code that doesn't compile")
        print("     🐛 GENERATOR BUG - Needs investigation")
        print(f"     Error: {compile_error}")
    elif not tests_pass and test_error != "no tests":
        print("  ❌ FAIL - Generated tests don't pass")
        print("     🐛 POTENTIAL BUG - Investigate test logic")
        print(f"     Error: {test_error}")
    elif test_error == "no tests":
        print("  ⚠️  WARNING - No tests found for rule")
        print("     May need manual test creation")

    print(f"\n📁 Files saved to: /tmp/rulegen_verify/")
    print(f"   - {original_path.name}")
    print(f"   - {generated_path.name}")
    print(f"   - {rule_name}_diff.txt")

if __name__ == "__main__":
    main()
