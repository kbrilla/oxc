import json
import sys

def analyze():
    try:
        with open("generator_test_comparison.json") as f:
            data = json.load(f)
    except FileNotFoundError:
        print("Error: generator_test_comparison.json not found.")
        return

    divergent = []
    severe_gaps = []

    divergent = []
    severe_gaps = []

    # Data is a list of rule objects
    for info in data:
        rule_kind = info.get("plugin", "unknown")
        rule_name = info.get("rule_name", "unknown")

        rust_count = info.get("rust_test_count", 0)
        js_count = info.get("js_test_count", 0)

        # Check for divergence (Rust > JS)
        if rust_count > js_count and js_count > 0:
            diff = rust_count - js_count
            pct = (diff / js_count * 100) if js_count > 0 else 0
            divergent.append({
                "rule": f"{rule_kind}/{rule_name}",
                "rust": rust_count,
                "js": js_count,
                "extra": diff,
                "pct": pct
            })

        # Check for severe gaps (JS > Rust)
        if js_count > rust_count:
            gap = js_count - rust_count
            if gap > 200:  # Severe gap threshold
                pct = (gap / js_count * 100) if js_count > 0 else 0
                severe_gaps.append({
                    "rule": f"{rule_kind}/{rule_name}",
                    "rust": rust_count,
                    "js": js_count,
                    "missing": gap,
                    "pct": pct
                })

    # Sort divergent by absolute difference
    divergent.sort(key=lambda x: x["extra"], reverse=True)

    # Sort gaps by missing count
    severe_gaps.sort(key=lambda x: x["missing"], reverse=True)

    print(f"=== CRITICAL: Rules with TOO MANY tests (Rust > JS) ===")
    print(f"Found {len(divergent)} rules\n")
    print(f"{'#':>3} {'Rule':<50} {'Rust':>5} {'JS':>5} {'Extra':>6} {'% Over'}")
    print("="*80)
    for i, rule in enumerate(divergent[:20], 1):
        print(f"{i:3}. {rule['rule']:<50} {rule['rust']:5} {rule['js']:5} {rule['extra']:6} +{rule['pct']:5.1f}%")

    print("\n" + "="*80 + "\n")

    print(f"=== HIGH PRIORITY: Rules with severe test gaps (missing > 200) ===")
    print(f"Found {len(severe_gaps)} rules\n")
    print(f"{'#':>3} {'Rule':<50} {'Rust':>5} {'JS':>5} {'Missing':>7} {'% Missing'}")
    print("="*80)
    for i, rule in enumerate(severe_gaps[:20], 1):
        print(f"{i:3}. {rule['rule']:<50} {rule['rust']:5} {rule['js']:5} {rule['missing']:7} {rule['pct']:5.1f}%")

if __name__ == "__main__":
    analyze()
