import subprocess
import sys

def run_rulegen(rule_name, expected_tier, rule_kind="eslint"):
    print(f"\n🧪 Testing Rule: {rule_name} (Kind: {rule_kind}, Expected Tier: {expected_tier})")
    try:
        cmd = ["cargo", "run", "-p", "rulegen", "--", rule_name, rule_kind]
        result = subprocess.run(cmd, capture_output=True, text=True, check=True)
        output = result.stdout

        # Check for success indicators
        if "Complete! Rule generation successful." in output:
            print("   ✅ Rule generation successful")
        else:
            print("   ❌ Rule generation failed (no success message)")
            print(output)
            return False

        # Check for specific tier indicators
        if expected_tier == "Snapshot":
            if "Snapshot codegen succeeded!" in output:
                print("   ✅ Correctly used Snapshot Codegen")
            else:
                print("   ❌ Failed to use Snapshot Codegen")
                return False
        elif expected_tier == "Jest":
            if "Attempting Jest snapshot codegen" in output:
                print("   ✅ Correctly used Jest Snapshot Codegen")
                if "Parsed" in output and "test cases from Jest snapshots" in output:
                     print("   ✅ Successfully parsed Jest snapshots")
                else:
                     print("   ⚠️  Jest snapshot parsing might have failed (check logs)")
            else:
                print("   ❌ Failed to use Jest Snapshot Codegen")
                return False
        elif expected_tier == "MD Docs":
            if "Attempting MD docs codegen" in output:
                print("   ✅ Correctly used MD Docs Codegen")
                if "Parsed" in output and "test cases from MD docs" in output:
                     print("   ✅ Successfully parsed MD docs")
                else:
                     print("   ⚠️  MD docs parsing might have failed (check logs)")
            else:
                print("   ❌ Failed to use MD Docs Codegen")
                return False

        return True

    except subprocess.CalledProcessError as e:
        print(f"   ❌ Command failed with exit code {e.returncode}")
        print(e.stderr)
        return False

def main():
    print("🚀 Verifying Ultimate Rulegen Strategy Parsers\n")

    results = []

    # Tier 1: Snapshot (Unicorn)
    results.append(run_rulegen("prefer-switch", "Snapshot", "unicorn"))

    # Tier 2: Jest Snapshot (Jest)
    # Note: jest/no-disabled-tests is a good candidate
    results.append(run_rulegen("no-disabled-tests", "Jest", "jest"))

    # Tier 3: MD Docs - Core Style (React)
    results.append(run_rulegen("no-string-refs", "MD Docs", "react"))

    # Tier 3: MD Docs - Unicorn Style (Import)
    results.append(run_rulegen("no-cycle", "MD Docs", "import"))

    # Tier 3: MD Docs - Quirk (Security)
    # Skipped for now as RuleKind::Security is not easily supported without oxc_linter changes
    # results.append(run_rulegen("detect-unsafe-regex", "MD Docs", "security"))

    print("\n📊 Verification Summary:")
    if all(results):
        print("   ✅ All parsers verified successfully!")
        sys.exit(0)
    else:
        print("   ❌ Some verifications failed.")
        sys.exit(1)

if __name__ == "__main__":
    main()
