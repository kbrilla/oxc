#!/usr/bin/env python3
"""
Regenerate all unicorn and regexp rule tests using the new snapshot strategy.
This script:
1. Lists all unicorn and regexp rules
2. Backs up current test files
3. Regenerates tests using rulegen
4. Creates a diff report showing what changed
"""

import subprocess
import os
import shutil
from pathlib import Path
import sys

REPO_ROOT = Path("/Users/krzbri/repos/oxc-main")
UNICORN_RULES_DIR = REPO_ROOT / "crates/oxc_linter/src/rules/unicorn"
REGEXP_RULES_DIR = REPO_ROOT / "crates/oxc_linter/src/rules/regexp"
BACKUP_DIR = REPO_ROOT / "test_backup"

def get_rule_files(rules_dir):
    """Get all .rs files in the rules directory."""
    rule_files = []
    for file in rules_dir.glob("*.rs"):
        # Skip mod.rs
        if file.name != "mod.rs":
            rule_files.append(file)
    return sorted(rule_files)

def rule_name_from_file(file_path):
    """Convert file name to rule name (e.g., prefer_switch.rs -> prefer-switch)."""
    return file_path.stem.replace("_", "-")

def backup_files(files, plugin_name):
    """Backup files before regeneration."""
    backup_plugin_dir = BACKUP_DIR / plugin_name
    backup_plugin_dir.mkdir(parents=True, exist_ok=True)

    for file in files:
        shutil.copy2(file, backup_plugin_dir / file.name)

    print(f"✅ Backed up {len(files)} {plugin_name} files to {backup_plugin_dir}")

def regenerate_rule(rule_name, plugin_name):
    """Run rulegen for a specific rule."""
    try:
        result = subprocess.run(
            ["cargo", "run", "-p", "rulegen", "--", rule_name, plugin_name],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            timeout=30
        )

        if result.returncode == 0:
            return True, None
        else:
            return False, result.stderr
    except subprocess.TimeoutExpired:
        return False, "Timeout"
    except Exception as e:
        return False, str(e)

def create_diff_report(plugin_name):
    """Create a diff report comparing backed up files to regenerated ones."""
    report_lines = [f"\n{'='*80}\n", f"DIFF REPORT: {plugin_name.upper()}\n", f"{'='*80}\n\n"]

    backup_plugin_dir = BACKUP_DIR / plugin_name
    if plugin_name == "unicorn":
        current_dir = UNICORN_RULES_DIR
    else:
        current_dir = REGEXP_RULES_DIR

    for backup_file in sorted(backup_plugin_dir.glob("*.rs")):
        current_file = current_dir / backup_file.name

        if current_file.exists():
            try:
                result = subprocess.run(
                    ["diff", "-u", str(backup_file), str(current_file)],
                    capture_output=True,
                    text=True
                )

                if result.stdout:
                    report_lines.append(f"\n{'─'*80}\n")
                    report_lines.append(f"FILE: {backup_file.name}\n")
                    report_lines.append(f"{'─'*80}\n")
                    report_lines.append(result.stdout)
                else:
                    report_lines.append(f"\n✅ {backup_file.name}: No changes\n")
            except Exception as e:
                report_lines.append(f"\n❌ {backup_file.name}: Error creating diff - {e}\n")

    return "".join(report_lines)

def main():
    print("🚀 Starting Unicorn and Regexp Test Regeneration\n")

    # Get all rule files
    unicorn_files = get_rule_files(UNICORN_RULES_DIR)
    regexp_files = get_rule_files(REGEXP_RULES_DIR)

    print(f"📊 Found {len(unicorn_files)} unicorn rules")
    print(f"📊 Found {len(regexp_files)} regexp rules\n")

    # Backup current files
    print("💾 Creating backups...")
    backup_files(unicorn_files, "unicorn")
    backup_files(regexp_files, "regexp")
    print()

    # Regenerate unicorn rules
    print("🔄 Regenerating Unicorn rules...")
    unicorn_results = []
    for i, file in enumerate(unicorn_files, 1):
        rule_name = rule_name_from_file(file)
        print(f"  [{i}/{len(unicorn_files)}] {rule_name}...", end=" ", flush=True)

        success, error = regenerate_rule(rule_name, "unicorn")
        unicorn_results.append((rule_name, success, error))

        if success:
            print("✅")
        else:
            print(f"❌ ({error[:50] if error else 'Unknown error'})")

    print()

    # Regenerate regexp rules
    print("🔄 Regenerating Regexp rules...")
    regexp_results = []
    for i, file in enumerate(regexp_files, 1):
        rule_name = rule_name_from_file(file)
        print(f"  [{i}/{len(regexp_files)}] {rule_name}...", end=" ", flush=True)

        success, error = regenerate_rule(rule_name, "regexp")
        regexp_results.append((rule_name, success, error))

        if success:
            print("✅")
        else:
            print(f"❌ ({error[:50] if error else 'Unknown error'})")

    print()

    # Generate diff reports
    print("📝 Creating diff reports...")
    unicorn_diff = create_diff_report("unicorn")
    regexp_diff = create_diff_report("regexp")

    # Save diff reports
    diff_report_path = REPO_ROOT / "test_regeneration_diff.txt"
    with open(diff_report_path, "w") as f:
        f.write(unicorn_diff)
        f.write("\n\n")
        f.write(regexp_diff)

    print(f"✅ Diff report saved to: {diff_report_path}\n")

    # Summary
    unicorn_success = sum(1 for _, success, _ in unicorn_results if success)
    regexp_success = sum(1 for _, success, _ in regexp_results if success)

    print("📊 SUMMARY")
    print(f"  Unicorn: {unicorn_success}/{len(unicorn_files)} successful")
    print(f"  Regexp:  {regexp_success}/{len(regexp_files)} successful")

    # List failures
    unicorn_failures = [(name, err) for name, success, err in unicorn_results if not success]
    regexp_failures = [(name, err) for name, success, err in regexp_results if not success]

    if unicorn_failures or regexp_failures:
        print("\n❌ FAILURES:")
        for name, err in unicorn_failures:
            print(f"  unicorn/{name}: {err[:100]}")
        for name, err in regexp_failures:
            print(f"  regexp/{name}: {err[:100]}")

    print(f"\n💾 Backup directory: {BACKUP_DIR}")
    print(f"📝 Diff report: {diff_report_path}")
    print("\n✨ Done!")

if __name__ == "__main__":
    main()
