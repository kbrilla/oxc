#!/usr/bin/env bash
# Batch regenerate all unicorn rule tests using --tests-only flag
# This preserves implementation code

RULES_DIR="crates/oxc_linter/src/rules/unicorn"
TOTAL=0
SUCCESS=0
FAILED=0

echo "🔄 Batch regenerating all unicorn rule tests (tests-only mode)"
echo ""

for file in "$RULES_DIR"/*.rs; do
    # Skip mod.rs
    if [[ "$(basename "$file")" == "mod.rs" ]]; then
        continue
    fi

    TOTAL=$((TOTAL + 1))
    rule=$(basename "$file" .rs | tr '_' '-')

    echo -n "[$TOTAL] $rule... "

    if cargo run -p rulegen --quiet -- "$rule" unicorn --tests-only 2>&1 | grep -q "Updated test section"; then
        echo "✅"
        SUCCESS=$((SUCCESS + 1))
    else
        echo "❌"
        FAILED=$((FAILED + 1))
    fi
done

echo ""
echo "========================================="
echo "SUMMARY"
echo "========================================="
echo "Total:   $TOTAL"
echo "Success: $SUCCESS"
echo "Failed:  $FAILED"
echo ""
