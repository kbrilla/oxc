#!/usr/bin/env bash
# Comprehensive Rule Generator Analysis Script
# Systematically tests all implemented rules and compares generated vs original tests

set -euo pipefail

echo "=== Comprehensive Rule Generator Analysis ==="
echo "Started: $(date)"
echo ""

# Output files
PROGRESS_FILE="generator_analysis_progress.md"
DETAILED_REPORT="generator_detailed_report.md"
SUMMARY_REPORT="generator_summary_report.md"
FAILED_RULES="generator_failed_rules.txt"

# Counters  
TOTAL_RULES=0
PROCESSED_RULES=0
SUCCESSFUL_GENERATION=0
FAILED_GENERATION=0
SKIPPED_TESTS_FOUND=0

# Get all implemented rules (excluding mod.rs and helper files)
echo "Discovering all implemented rules..."
mapfile -t ALL_RULES < <(find crates/oxc_linter/src/rules -name "*.rs" -type f | \
    grep -v "/mod.rs" | \
    grep -v "return_checker" | \
    sed 's|.*/\([^/]*\)/\([^/]*\)\.rs|\1/\2|' | \
    sort | \
    tr '/' '-')

TOTAL_RULES=${#ALL_RULES[@]}
echo "Found $TOTAL_RULES implemented rules"
echo ""

# Initialize detailed report
cat > "$DETAILED_REPORT" << 'EOF'
# Comprehensive Rule Generator Analysis - Detailed Report

## Overview
This report contains detailed analysis of test generation for all implemented rules.

## Rules Analyzed

EOF

# Initialize summary for quick updates
cat > "$SUMMARY_REPORT" << 'EOF'
# Rule Generator Analysis - Summary

## Quick Stats
- **Total Rules**: TBD
- **Successfully Generated**: TBD
- **Failed Generation**: TBD
- **Rules with Skipped Tests**: TBD

## Phase Progress
EOF

# Process each rule
for rule in "${ALL_RULES[@]}"; do
    ((PROCESSED_RULES++))
    
    # Convert back to plugin/rule format
    PLUGIN=$(echo "$rule" | cut -d'-' -f1)
    RULE_NAME=$(echo "$rule" | sed "s/${PLUGIN}-//")
    
    echo "[$PROCESSED_RULES/$TOTAL_RULES] Processing: $PLUGIN/$RULE_NAME"
    
    # Try to generate tests
    if cargo run --bin rulegen -- "$RULE_NAME" > "/tmp/rulegen_${rule}.log" 2>&1; then
        ((SUCCESSFUL_GENERATION++))
        
        # Check if skipped tests were reported
        if grep -q "FIXME" "/tmp/rulegen_${rule}.log" 2>/dev/null; then
            ((SKIPPED_TESTS_FOUND++))
            echo "  ⚠️  Contains skipped tests"
        else
            echo "  ✅ Generated successfully"
        fi
    else
        ((FAILED_GENERATION++))
        echo "  ❌ Generation failed"
        echo "$PLUGIN/$RULE_NAME" >> "$FAILED_RULES"
    fi
    
    # Update progress every 10 rules
    if ((PROCESSED_RULES % 10 == 0)); then
        echo ""
        echo "Progress: $PROCESSED_RULES/$TOTAL_RULES rules processed"
        echo "  ✅ Successful: $SUCCESSFUL_GENERATION"
        echo "  ❌ Failed: $FAILED_GENERATION"
        echo "  ⚠️  With skipped tests: $SKIPPED_TESTS_FOUND"
        echo ""
    fi
done

echo ""
echo "=== Analysis Complete ==="
echo "Total Rules: $TOTAL_RULES"
echo "Successfully Generated: $SUCCESSFUL_GENERATION"
echo "Failed Generation: $FAILED_GENERATION"
echo "Rules with Skipped Tests: $SKIPPED_TESTS_FOUND"
echo ""
echo "Reports generated:"
echo "  - $DETAILED_REPORT"
echo "  - $SUMMARY_REPORT"
echo "  - $FAILED_RULES"
