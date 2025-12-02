#!/usr/bin/env python3
"""
Safe test regeneration that ONLY updates the #[test] fn test() section.
This preserves all implementation code, imports, and rule logic.
"""

import subprocess
import re
from pathlib import Path
import sys

REPO_ROOT = Path("/Users/krzbri/repos/oxc-main")
UNICORN_RULES_DIR = REPO_ROOT / "crates/oxc_linter/src/rules/unicorn"

def extract_test_section(content):
    """Extract just the #[test] fn test() {...} section from a Rust file."""
    # Match from #[test] to the end of the test function
    pattern = r'(#\[test\]\s+fn test\(\) \{.*?\n\})'
    match = re.search(pattern, content, re.DOTALL)
    if match:
        return match.group(1)
    return None

def replace_test_section(original_content, new_test_section):
    """Replace the test section in original content with new test section."""
    # Pattern to match the old test section
    pattern = r'#\[test\]\s+fn test\(\) \{.*?\n\}'

    # Replace with new test section
    updated = re.sub(pattern, new_test_section, original_content, count=1, flags=re.DOTALL)

    return updated

def regenerate_tests_for_rule(rule_name, plugin_name="unicorn"):
    """Regenerate just the test section for a rule."""
    kebab_name = rule_name.replace("_", "-")
    rule_file = UNICORN_RULES_DIR / f"{rule_name}.rs"

    if not rule_file.exists():
        print(f"  ⚠️  File not found: {rule_file}")
        return False

    # Read original file
    original_content = rule_file.read_text()

    # Generate new version with rulegen to a temp location
    temp_file = REPO_ROOT / f"temp_{rule_name}.rs"

    try:
        # Run rulegen
        result = subprocess.run(
            ["cargo", "run", "-p", "rulegen", "--", kebab_name, plugin_name],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            timeout=30
        )

        if result.returncode != 0:
            print(f"  ❌ Rulegen failed: {result.stderr[:100]}")
            return False

        # Read the newly generated file
        if not rule_file.exists():
            print(f"  ❌ Generated file not found")
            return False

        new_content = rule_file.read_text()

        # Extract test section from new content
        new_test_section = extract_test_section(new_content)
        if not new_test_section:
            print(f"  ⚠️  No test section found in generated file")
            return False

        # Replace test section in original content
        updated_content = replace_test_section(original_content, new_test_section)

        # Verify we actually made a change and preserved implementation
        if "impl Rule for" not in updated_content:
            print(f"  ❌ Implementation code lost!")
            # Restore original
            rule_file.write_text(original_content)
            return False

        # Write the updated content
        rule_file.write_text(updated_content)

        print(f"  ✅ Updated test section only")
        return True

    except subprocess.TimeoutExpired:
        print(f"  ❌ Timeout")
        return False
    except Exception as e:
        print(f"  ❌ Error: {e}")
        return False
    finally:
        # Clean up temp file if it exists
        if temp_file.exists():
            temp_file.unlink()

def main():
    print("🔄 Safe Test-Only Regeneration for Unicorn Rules\n")

    # Get all unicorn rule files
    rule_files = sorted([f for f in UNICORN_RULES_DIR.glob("*.rs") if f.name != "mod.rs"])

    print(f"Found {len(rule_files)} unicorn rules\n")

    results = []
    for i, rule_file in enumerate(rule_files, 1):
        rule_name = rule_file.stem
        print(f"[{i}/{len(rule_files)}] {rule_name}...", end=" ")

        success = regenerate_tests_for_rule(rule_name)
        results.append((rule_name, success))

    # Summary
    print(f"\n{'='*80}")
    print("SUMMARY")
    print(f"{'='*80}\n")

    successful = sum(1 for _, s in results if s)
    print(f"Total: {len(results)}")
    print(f"Successful: {successful}/{len(results)} ({successful*100//len(results)}%)")

    failed = [(name, s) for name, s in results if not s]
    if failed:
        print(f"\nFailed ({len(failed)}):")
        for name, _ in failed:
            print(f"  - {name}")

    print("\n✨ Done!")

    return 0 if successful == len(results) else 1

if __name__ == "__main__":
    sys.exit(main())
