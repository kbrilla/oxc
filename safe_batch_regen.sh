#!/bin/bash

# Safe Batch Test Regeneration Script
# Uses --safe flag to preserve custom tests while merging upstream

set -e  # Exit on error

BACKUP_DIR="test_backup_safe_$(date +%Y%m%d_%H%M%S)"
LOG_FILE="safe_regen_log_$(date +%Y%m%d_%H%M%S).txt"

echo "Creating backup in $BACKUP_DIR..." | tee -a "$LOG_FILE"
mkdir -p "$BACKUP_DIR"
cp -r crates/oxc_linter/src/rules/unicorn "$BACKUP_DIR/"

# Test batch - 3 rules
TEST_RULES=(
    "consistent-function-scoping"
    "error-message"
    "explicit-length-check"
)

echo "Starting TEST BATCH (3 rules)..." | tee -a "$LOG_FILE"
for rule in "${TEST_RULES[@]}"; do
    echo "Regenerating $rule..." | tee -a "$LOG_FILE"
    cargo run -p rulegen -- "$rule" unicorn --safe 2>&1 | tee -a "$LOG_FILE"

    if [ ${PIPESTATUS[0]} -ne 0 ]; then
        echo "ERROR: Failed to regenerate $rule" | tee -a "$LOG_FILE"
        echo "Restore with: cp $BACKUP_DIR/unicorn/*.rs crates/oxc_linter/src/rules/unicorn/" | tee -a "$LOG_FILE"
        exit 1
    fi
done

echo "Test batch complete! Verifying compilation..." | tee -a "$LOG_FILE"
cargo test -p oxc_linter --lib -- --list 2>&1 | head -20 | tee -a "$LOG_FILE"

if [ $? -eq 0 ]; then
    echo "✅ TEST BATCH SUCCESS!" | tee -a "$LOG_FILE"
    echo "Backup saved in: $BACKUP_DIR" | tee -a "$LOG_FILE"
    echo "Log saved in: $LOG_FILE" | tee -a "$LOG_FILE"
else
    echo "❌ Compilation failed!" | tee -a "$LOG_FILE"
    echo "Restore with: cp $BACKUP_DIR/unicorn/*.rs crates/oxc_linter/src/rules/unicorn/" | tee -a "$LOG_FILE"
    exit 1
fi
