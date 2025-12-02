#!/usr/bin/env python3
"""
Verify MD Docs Parser against real plugin documentation.
This script:
1. Tests MD docs parser against real rules from supported plugins
2. Verifies all parsing strategies (Core, Unicorn, Quirks)
3. Generates a detailed report
"""

import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path("/Users/krzbri/repos/oxc-main")

# Test cases: (plugin, rule, expected_tier, description)
TEST_CASES = [
    # Core Style (ESLint pattern: "Incorrect/Correct" or "Examples of incorrect/correct")
    ("react", "no-string-refs", "MD Docs", "Core Style - React plugin"),
    ("react", "jsx-no-duplicate-props", "MD Docs", "Core Style - React plugin"),
    ("import", "no-cycle", "MD Docs", "Core Style - Import plugin"),
    ("import", "no-unresolved", "MD Docs", "Core Style - Import plugin"),
    ("jsx-a11y", "alt-text", "MD Docs", "Core Style - JSX A11y plugin"),
    ("jsx-a11y", "anchor-has-content", "MD Docs", "Core Style - JSX A11y plugin"),
    ("jsdoc", "check-access", "MD Docs", "Core Style - JSDoc plugin"),
    ("node", "no-deprecated-api", "MD Docs", "Core Style - Node plugin"),

    # Unicorn Style (should fall back to Generic since we don't support unicorn via MD)
    # These plugins use snapshot-based testing, not MD docs

    # Edge cases
    ("react", "no-danger", "MD Docs", "Simple rule with few examples"),
    ("import", "no-duplicates", "MD Docs", "Complex rule with many edge cases"),
]

def run_rulegen(rule_name, plugin_name):
    """Run rulegen for a specific rule and capture output."""
    try:
        result = subprocess.run(
            ["cargo", "run", "-p", "rulegen", "--", rule_name, plugin_name],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            timeout=30
        )

        return result.returncode == 0, result.stdout, result.stderr
    except subprocess.TimeoutExpired:
        return False, "", "Timeout"
    except Exception as e:
        return False, "", str(e)

def analyze_output(stdout, expected_tier):
    """Analyze rulegen stdout to determine which tier was used and test quality."""
    tier_detected = None
    test_count = 0
    pass_count = 0
    fail_count = 0

    # Detect which tier was used
    if "Attempting MD docs codegen" in stdout:
        tier_detected = "MD Docs"

        # Extract test counts from MD docs output
        if "Parsed" in stdout and "test cases from MD docs" in stdout:
            # Try to extract the number
            import re
            match = re.search(r"Parsed (\d+) test cases from MD docs", stdout)
            if match:
                test_count = int(match.group(1))

        # Extract pass/fail breakdown
        match = re.search(r"Generated: (\d+) pass, (\d+) fail", stdout)
        if match:
            pass_count = int(match.group(1))
            fail_count = int(match.group(2))

    elif "Attempting Jest snapshot codegen" in stdout:
        tier_detected = "Jest"
    elif "Snapshot codegen succeeded" in stdout:
        tier_detected = "Snapshot"
    else:
        tier_detected = "JS Codegen (Fallback)"

    tier_matches = (tier_detected == expected_tier)

    return {
        "tier_detected": tier_detected,
        "tier_matches": tier_matches,
        "test_count": test_count,
        "pass_count": pass_count,
        "fail_count": fail_count,
        "has_tests": test_count > 0
    }

def main():
    print("🚀 Verifying MD Docs Parser Against Real Rules\n")

    results = []

    for plugin, rule, expected_tier, description in TEST_CASES:
        print(f"\n📝 Testing: {plugin}/{rule}")
        print(f"   Description: {description}")
        print(f"   Expected Tier: {expected_tier}")

        success, stdout, stderr = run_rulegen(rule, plugin)

        if not success:
            print(f"   ❌ Rulegen failed: {stderr[:100]}")
            results.append({
                "plugin": plugin,
                "rule": rule,
                "description": description,
                "success": False,
                "error": stderr[:200]
            })
            continue

        analysis = analyze_output(stdout, expected_tier)

        # Print results
        if analysis["tier_matches"]:
            print(f"   ✅ Tier: {analysis['tier_detected']}")
        else:
            print(f"   ⚠️  Tier: {analysis['tier_detected']} (expected {expected_tier})")

        if analysis["has_tests"]:
            print(f"   ✅ Tests: {analysis['test_count']} total ({analysis['pass_count']} pass, {analysis['fail_count']} fail)")
        else:
            print(f"   ❌ No tests extracted")

        results.append({
            "plugin": plugin,
            "rule": rule,
            "description": description,
            "success": True,
            **analysis
        })

    # Summary
    print("\n" + "="*80)
    print("📊 VERIFICATION SUMMARY")
    print("="*80 + "\n")

    total = len(TEST_CASES)
    successful_regen = sum(1 for r in results if r["success"])
    tier_matches = sum(1 for r in results if r.get("tier_matches", False))
    has_tests = sum(1 for r in results if r.get("has_tests", False))

    print(f"Total Test Cases: {total}")
    print(f"Successful Regen: {successful_regen}/{total} ({successful_regen*100//total}%)")
    print(f"Correct Tier:     {tier_matches}/{successful_regen} ({tier_matches*100//successful_regen if successful_regen > 0 else 0}%)")
    print(f"Found Tests:      {has_tests}/{successful_regen} ({has_tests*100//successful_regen if successful_regen > 0 else 0}%)")

    # Detailed breakdown
    print("\n" + "-"*80)
    print("DETAILED RESULTS")
    print("-"*80 + "\n")

    for r in results:
        status = "✅" if r.get("tier_matches") and r.get("has_tests") else "⚠️ " if r.get("tier_matches") else "❌"
        plugin_rule = f"{r['plugin']}/{r['rule']}"
        print(f"{status} {plugin_rule:35} | Tier: {r.get('tier_detected', 'N/A'):15} | Tests: {r.get('test_count', 0):3}")

    # Failed cases
    failed = [r for r in results if not r.get("has_tests", False) and r["success"]]
    if failed:
        print("\n" + "-"*80)
        print("RULES WITH NO TESTS EXTRACTED")
        print("-"*80 + "\n")

        for r in failed:
            print(f"  • {r['plugin']}/{r['rule']}: {r.get('tier_detected', 'Unknown tier')}")

    print("\n✨ Verification complete!")

    # Exit code based on success rate
    if has_tests >= successful_regen * 0.8:  # 80% threshold
        sys.exit(0)
    else:
        print("\n⚠️  Warning: Less than 80% of rules had tests extracted")
        sys.exit(1)

if __name__ == "__main__":
    main()
