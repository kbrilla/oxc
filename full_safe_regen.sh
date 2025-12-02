#!/bin/bash

# Full Unicorn Safe Batch Regeneration
# Process all 117 rules in batches of 10 (safe merge is default)

set -e

BACKUP_DIR="test_backup_full_$(date +%Y%m%d_%H%M%S)"
LOG_FILE="full_regen_log_$(date +%Y%m%d_%H%M%S).txt"

echo "========================================" | tee -a "$LOG_FILE"
echo "FULL UNICORN BATCH REGENERATION" | tee -a "$LOG_FILE"
echo "Started: $(date)" | tee -a "$LOG_FILE"
echo "========================================" | tee -a "$LOG_FILE"

echo "Creating backup in $BACKUP_DIR..." | tee -a "$LOG_FILE"
mkdir -p "$BACKUP_DIR"
cp -r crates/oxc_linter/src/rules/unicorn "$BACKUP_DIR/"

# All 117 unicorn rules
RULES=(
    catch-error-name
    consistent-assert
    consistent-date-clone
    consistent-empty-array-spread
    consistent-existence-index-check
    consistent-function-scoping
    empty-brace-spaces
    error-message
    escape-case
    explicit-length-check
    filename-case
    new-for-builtins
    no-abusive-eslint-disable
    no-accessor-recursion
    no-anonymous-default-export
    no-array-callback-reference
    no-array-for-each
    no-array-method-this-argument
    no-array-reduce
    no-array-reverse
    no-array-sort
    no-await-expression-member
    no-await-in-promise-methods
    no-console-spaces
    no-document-cookie
    no-empty-file
    no-hex-escape
    no-instanceof-array
    no-instanceof-builtins
    no-invalid-fetch-options
    no-invalid-remove-event-listener
    no-length-as-slice-end
    no-lonely-if
    no-magic-array-flat-depth
    no-negation-in-equality-check
    no-nested-ternary
    no-new-array
    no-new-buffer
    no-null
    no-object-as-default-parameter
    no-process-exit
    no-single-promise-in-promise-methods
    no-static-only-class
    no-thenable
    no-this-assignment
    no-typeof-undefined
    no-unnecessary-array-flat-depth
    no-unnecessary-array-splice-count
    no-unnecessary-await
    no-unnecessary-slice-end
    no-unreadable-array-destructuring
    no-unreadable-iife
    no-useless-collection-argument
    no-useless-error-capture-stack-trace
    no-useless-fallback-in-spread
    no-useless-length-check
    no-useless-promise-resolve-reject
    no-useless-switch-case
    no-useless-undefined
    no-zero-fractions
    number-literal-case
    numeric-separators-style
    prefer-add-event-listener
    prefer-array-find
    prefer-array-flat
    prefer-array-flat-map
    prefer-array-index-of
    prefer-array-some
    prefer-at
    prefer-bigint-literals
    prefer-blob-reading-methods
    prefer-class-fields
    prefer-classlist-toggle
    prefer-code-point
    prefer-date-now
    prefer-dom-node-append
    prefer-dom-node-dataset
    prefer-dom-node-remove
    prefer-dom-node-text-content
    prefer-event-target
    prefer-global-this
    prefer-includes
    prefer-logical-operator-over-ternary
    prefer-math-min-max
    prefer-math-trunc
    prefer-modern-dom-apis
    prefer-modern-math-apis
    prefer-native-coercion-functions
    prefer-negative-index
    prefer-node-protocol
    prefer-number-properties
    prefer-object-from-entries
    prefer-optional-catch-binding
    prefer-prototype-methods
    prefer-query-selector
    prefer-reflect-apply
    prefer-regexp-test
    prefer-response-static-json
    prefer-set-has
    prefer-set-size
    prefer-spread
    prefer-string-raw
    prefer-string-replace-all
    prefer-string-slice
    prefer-string-starts-ends-with
    prefer-string-trim-start-end
    prefer-structured-clone
    prefer-switch
    prefer-top-level-await
    prefer-type-error
    require-array-join-separator
    require-module-specifiers
    require-number-to-fixed-digits-argument
    require-post-message-target-origin
    switch-case-braces
    text-encoding-identifier-case
    throw-new-error
)

TOTAL=${#RULES[@]}
SUCCESS=0
FAILED=0
BATCH_SIZE=10

echo "Processing $TOTAL rules in batches of $BATCH_SIZE..." | tee -a "$LOG_FILE"

for ((i=0; i<$TOTAL; i++)); do
    rule="${RULES[$i]}"
    batch_num=$((i / BATCH_SIZE + 1))
    batch_pos=$((i % BATCH_SIZE + 1))

    echo "" | tee -a "$LOG_FILE"
    echo "[$((i+1))/$TOTAL] [Batch $batch_num:$batch_pos] Regenerating $rule..." | tee -a "$LOG_FILE"

    if cargo run -p rulegen -- "$rule" unicorn 2>&1 | tee -a "$LOG_FILE"; then
        SUCCESS=$((SUCCESS + 1))
        echo "  ✅ Success" | tee -a "$LOG_FILE"
    else
        FAILED=$((FAILED + 1))
        echo "  ❌ Failed" | tee -a "$LOG_FILE"
    fi

    # Checkpoint every batch
    if [ $((i % BATCH_SIZE)) -eq $((BATCH_SIZE - 1)) ]; then
        echo "" | tee -a "$LOG_FILE"
        echo "=== BATCH $batch_num COMPLETE ===" | tee -a "$LOG_FILE"
        echo "Progress: $((i+1))/$TOTAL rules processed" | tee -a "$LOG_FILE"
        echo "Success: $SUCCESS, Failed: $FAILED" | tee -a "$LOG_FILE"
        echo "=============================" | tee -a "$LOG_FILE"
    fi
done

echo "" | tee -a "$LOG_FILE"
echo "========================================" | tee -a "$LOG_FILE"
echo "REGENERATION COMPLETE" | tee -a "$LOG_FILE"
echo "Finished: $(date)" | tee -a "$LOG_FILE"
echo "Total: $TOTAL rules" | tee -a "$LOG_FILE"
echo "Success: $SUCCESS rules" | tee -a "$LOG_FILE"
echo "Failed: $FAILED rules" | tee -a "$LOG_FILE"
echo "========================================" | tee -a "$LOG_FILE"
echo "Backup: $BACKUP_DIR" | tee -a "$LOG_FILE"
echo "Log: $LOG_FILE" | tee -a "$LOG_FILE"
echo "========================================" | tee -a "$LOG_FILE"

if [ $FAILED -gt 0 ]; then
    echo "⚠️  Some rules failed. Review log for details." | tee -a "$LOG_FILE"
    exit 1
else
    echo "✅ ALL RULES REGENERATED SUCCESSFULLY!" | tee -a "$LOG_FILE"
fi
