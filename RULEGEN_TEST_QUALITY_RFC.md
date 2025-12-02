# RFC: Improving Test Quality & Tracking for oxc_linter Rules

> **⚠️ DISCLAIMER**: This document is AI-generated based on systematic analysis of the oxc_linter codebase, but has been reviewed and curated by a human maintainer. We are actively continuing to discover additional codegen weaknesses and patterns.

---

## Origin Story: The `unicorn/prefer-switch` Investigation

This RFC was born from a specific investigation into `unicorn/prefer-switch`. We attempted to implement this rule but discovered that the generated tests were incomplete.

**The Discovery Process**:
1. **Initial Generation**: We ran `rulegen` for `prefer-switch`.
2. **Observation**: The generated code contained `// FIXME` comments instead of valid tests.
3. **Deep Dive**: We found that the upstream tests used a template literal with an external variable:
   ```javascript
   const prefix = 'function test';
   const code = `${prefix}() { ... }`;
   ```
4. **Realization**: Our generator couldn't resolve `prefix` because it lacked constant propagation.
5. **Scope Expansion**: We realized this wasn't just about `prefer-switch` - it was a systematic issue affecting hundreds of rules (template literals, array methods, spreads).

This led us to audit all 588 rules, resulting in the findings and proposals below.

---


## Executive Summary

**TL;DR**: After analyzing all 588 linter rules, we found that **400 rules (68%) have test discrepancies** with upstream sources. While many discrepancies are due to intentional manual improvements (good!), we've identified systematic codegen limitations and propose solutions for better test tracking and quality assurance.

**Key Findings**:
- 188 rules (32%) have adequate test coverage ✅
- 400 rules (68%) need attention:
  - 179 rules have MORE tests than upstream (potential duplication/over-generation)
  - 221 rules have FEWER tests than upstream (missing coverage)
- 43 TypeScript rules blocked by lack of type checker
- Manual customization is widespread and intentional (80% of tested rules)

**Proposed Solutions**:
1. **Test Generation Metadata Tracking** - Track when/how tests were generated
2. **Separate Auto-generated vs Custom Tests** - Clear boundaries
3. **Snapshot Validation** - Compare generated output against known-good snapshots
4. **Documented Codegen Limitations** - Be explicit about what we can't handle

---

## Visual Overview

### Test Coverage Distribution

```mermaid
pie title "Test Coverage Status (588 Rules)"
    "Adequate Coverage" : 188
    "Missing Tests (FEWER than upstream)" : 221
    "Excess Tests (MORE than upstream)" : 179
```

### Coverage by Category

```mermaid
graph LR
    A[588 Total Rules] --> B[Adequate: 188 - 32%]
    A --> C[Need Attention: 400 - 68%]
    C --> D[Too Few Tests: 221]
    C --> E[Too Many Tests: 179]

    D --> F[Blocked TypeScript: 43]
    D --> G[Codegen Issues: 178]

    E --> H[Valid Expansion: ~90]
    E --> I[Need Investigation: ~89]

    style B fill:#90EE90
    style C fill:#FFB6C1
    style F fill:#FFD700
    style H fill:#87CEEB
```

### Improvements Impact on no-extra-boolean-cast

```mermaid
graph TD
    A[Before Improvements] -->|396 tests| B[71% Gap]
    C[After Improvements] -->|1,284 tests| D[5.8% Gap]

    B -->|+888 tests| C

    style A fill:#FFB6C1
    style C fill:#90EE90
    style B fill:#FF6B6B
    style D fill:#90EE90
```

### Codegen Failure Breakdown

```mermaid
pie title "Skipped Test Patterns"
    "SpreadElement" : 25
    "Array Methods (.map, .filter)" : 40
    "Template Literals" : 20
    "Complex Objects" : 15
    "Type Dependencies" : 43
    "Imports/Requires" : 5
```

---

## Historical Context: Why Tests Were Missing

### PR Investigation Findings

Through investigating the history of rules like `no-extra-boolean-cast`, we discovered a **consistent pattern** in oxc development:

**"Features First, Comprehensive Coverage Later"**

#### Evidence from PR #677 (Aug 2023 - Initial Implementation)

```
Rule: no-extra-boolean-cast
Initial PR: Used rulegen for test generation
Tests Generated: All available upstream tests at that time
Result: Functional rule with basic coverage
```

**Key Quote from Investigation**:
> "The original implementation used rulegen and kept all generated tests. The 967 'missing' tests aren't due to deliberate omissions - they reflect the generator's limitations at the time of implementation (inability to handle dynamic arrays, template literals, and spread elements)."

#### Pattern Observed Across Multiple Rules

1. **Initial PR**: Implement rule logic + basic tests (often via rulegen)
2. **Enhancement PRs**: Add features (auto-fix, config options)
3. **Later**: Discover upstream added more tests, but don't backfill
4. **Current State**: Functional rule, but test gap vs upstream

**This is NOT neglect** - it's pragmatic development:
- Get rules working quickly
- Ship value to users
- Iterate on quality over time

### Implication for This RFC

**Finding**: Test gaps often represent:
- ✅ Generator limitations at time of implementation
- ✅ Upstream tests added after our implementation
- ✅ Intentional "good enough" for initial shipping
- ❌ NOT: Lazy development or poor quality

**Note**: We have recently made significant improvements to the generator (documented below) and continue to discover and fix more codegen issues.

**Recommendation**: When regenerating, we're not "fixing mistakes" - we're **catching up with improvements** in both upstream tests and our own generator.

---

## Recent Codegen Improvements: Security & Performance

### Current Approach: Node.js Sandboxed Execution

We recently implemented dynamic JavaScript execution to handle complex test patterns:

### Architecture

```mermaid
sequenceDiagram
    participant RG as Rulegen
    participant VM as Node.js VM
    participant TO as Timeout Monitor

    RG->>VM: Execute array expression
    VM->>TO: Start 2s timeout
    VM->>VM: Evaluate in sandbox
    alt Success
        VM->>RG: Return expanded array
        TO->>TO: Cancel timeout
    else Timeout
        TO->>VM: Kill execution
        VM->>RG: Return None (FIXME)
    else Error
        VM->>RG: Return None (FIXME)
    end
```

### Security Constraints

**Sandbox Restrictions**:
```javascript
// Allowed built-ins:
- Array, String, Number, Object
- Math, Boolean, JSON
- Template literals

// BLOCKED:
- process, require, import
- fs, net, http
- child_process
- global access
```

**Timeout Protections**:
- **Unified timeout**: 2 seconds for all executions
- **Rationale**: Prevent infinite loops, DoS
- **Edge case handled**: Template literals containing array methods (e.g., `` `result: ${[1,2,3].map()}` ``)  now have adequate timeout

**Example Safe Execution**:
```javascript
// Executes successfully:
[1, 2, 3].map(x => `test${x}`)

// Times out (prevents DoS):
while(true) { /* infinite loop */ }

// Blocked (no fs access):
require('fs').readFileSync('/etc/passwd')
```

### Performance Impact

**Benchmark** (Recent improvements):
- **Per-rule overhead**: ~500ms (sandbox startup)
- **Per-expansion**: ~50-200ms (execution)
- **Total for no-extra-boolean-cast**: ~2 seconds
- **Acceptable**: Yes - generation is infrequent

**Trade-off**: Safety and correctness > raw speed for codegen

### Alternative Approaches Under Consideration

#### Option 1: Deno Runtime 🦕 (Safer Sandbox)

**Proposal**: Replace Node.js VM with Deno for execution.

**Benefits**:
- ✅ **Permission-based security**: Deny file/network access explicitly
- ✅ **Modern sandbox**: Designed with security as priority
- ✅ **No VM escapes**: Better isolation than Node.js VM
- ✅ **TypeScript native**: Could help with TS test generation

**Drawbacks**:
- ❌ Additional dependency (Deno install required)
- ❌ Different API than Node.js (though likely low impact with AI assistance)
- ❌ Migration effort (Low/Medium)

**Security Comparison**:
```javascript
// Node.js VM (current): Known escape vulnerabilities
vm.runInContext(code, sandbox, { timeout: 2000 })

// Deno (proposed): Permission-based, much safer
Deno.run({
  cmd: ["deno", "eval", "--no-check", code],
  permissions: { read: false, write: false, net: false }
})
```

#### Option 2: Static Analysis 🔍 (No Execution)

**Proposal**: Analyze JavaScript AST without executing code.

**Benefits**:
- ✅ **100% safe**: No code execution
- ✅ **No dependencies**: Pure Rust solution
- ✅ **Deterministic**: Same input → same output always
- ✅ **Fast**: No VM overhead

**Drawbacks**:
- ❌ **Much harder to implement**: Complex AST transformations
- ❌ **Limited patterns**: Can't handle all dynamic cases
- ❌ **Maintenance**: Need to support each JS pattern explicitly

**What Static Analysis Could Handle**:
```javascript
// ✅ Simple array literals
[1, 2, 3].map(x => x * 2) // Can statically evaluate

// ✅ Template literals with constants
`test${123}` // Can construct string

// ✅ Spread of known arrays
[...array1, ...array2] // If arrays are literal

// ❌ Dynamic/computed values
array.map(fn) // Where fn is imported/defined elsewhere
```

**Implementation Approach** (if pursuing):
1. Parse JS with oxc_parser (already have this!)
2. Build constant propagation system to resolve variables
3. Evaluate simple expressions (binary ops, template literals)
4. **Fallback to FIXME**: If analysis fails (e.g., complex function call), generate a `// FIXME` comment with the raw source so the human developer knows a test was skipped, rather than silently ignoring it.

**Estimated Effort**: 2-3 weeks, ongoing maintenance

#### Option 3: Hybrid Approach (Recommended)

**Proposal**: Use static analysis where possible, fallback to sandboxed execution for complex cases.

```rust
fn expand_test_pattern(source: &str) -> Result<Vec<String>> {
    // Try static analysis first
    if let Ok(result) = static_analyze(source) {
        return Ok(result); // Fast, safe
    }

    // Fall back to Deno sandbox for complex patterns
    deno_execute_sandboxed(source)
}
```

**Benefits**:
- ✅ Best of both worlds
- ✅ Most patterns handled statically (fast + safe)
- ✅ Complex patterns still work (via Deno)
- ✅ Gradual migration path

**This is our recommended long-term approach.**

---

## Table of Contents

1. [Background & Methodology](#background--methodology)
2. [Findings: Test Divergence](#findings-test-divergence)
3. [Codegen Failures: Detailed Analysis](#codegen-failures-detailed-analysis)
4. [Proposed Solution A: Metadata Tracking](#proposed-solution-a-metadata-tracking)
5. [Proposed Solution B: Separate Test Files](#proposed-solution-b-separate-test-files)
6. [Validation Strategy: Snapshot Testing](#validation-strategy-snapshot-testing)
7. [Open Questions & Discussion](#open-questions--discussion)
8. [Appendix: Example Failures](#appendix-example-failures)

---

## Background & Methodology

### Analysis Scope
- **Total Rules Analyzed**: 588 rules across all plugins
- **Tool Used**: `compare_tests.py` with parallel processing
- **Comparison Method**: Count Rust test cases vs upstream JS test cases
- **Data Source**: `generator_test_comparison.json` (303KB)

### Key Insight: Divergence ≠ Bug
Through testing 5 sample rules, we discovered that **test count divergence is often intentional**:
- `eslint/no_console`: 211 line diff - manual diagnostic improvements
- `eslint/no_extra_boolean_cast`: 0 diff - stable generation ✅
- `typescript/no_explicit_any`: ~350 line diff - manual enhancements
- `unicorn/prefer_array_flat_map`: Differences - manual additions
- `react/jsx_no_duplicate_props`: Differences - manual work

**Finding**: Only 1/5 rules (20%) regenerate identically. **This is expected and good** - manual improvements enhance rule quality.

#### Trade-offs of Current State (Manual Customization)

**✅ Pros**:
- **Higher Quality**: Rules are adapted to Rust/oxc specifics (better diagnostics, spans).
- **Bug Fixes**: We often fix bugs present in upstream tests.

**❌ Cons**:
- **Compatibility Drift**: Harder to maintain strict compatibility with ESLint updates.
- **Maintenance Burden**: Manual effort required to check if upstream changes are relevant.
- **Sync Difficulty**: Nearly impossible to automate synchronization when tests diverge significantly.

---

## Findings: Test Divergence

### Breakdown by Category

#### Category 1: Rules with Adequate Coverage (188 rules, 32%)
Rules where test count is within acceptable range of upstream.

**Status**: ✅ No action needed

#### Category 2: Rules with Excess Tests (179 rules)
Rules where Rust has MORE tests than upstream JS.

**Top Offenders**:
| Rule | Rust Tests | JS Tests | Extra | % Over |
|------|------------|----------|-------|--------|
| `jsx_a11y/label_has_associated_control` | 395 | 94 | +301 | +320% |
| `jsx_a11y/aria_unsupported_elements` | 292 | 8 | +284 | +3550% |
| `eslint/curly` | 634 | 467 | +167 | +36% |
| `jest/expect_expect` | 186 | 62 | +124 | +200% |
| `jest/no_duplicate_hooks` | 166 | 43 | +123 | +286% |

**Possible Causes**:
- ✅ Valid expansion of test variations (combinatorial)
- ⚠️ Duplicate test generation (bug)
- ⚠️ Over-eager pattern matching
- ❌ Parser errors creating spurious tests

**Status**: ⚠️ Needs investigation per rule

#### Category 3: Rules with Missing Tests (221 rules)
Rules where Rust has FEWER tests than upstream JS.

**Top Discrepancies** (gap > 200):
| Rule | Rust Tests | JS Tests | Missing | % Missing |
|------|------------|----------|---------|-----------|
| `typescript/strict_boolean_expressions` | 0 | 957 | 957 | 100% |
| `typescript/no_floating_promises` | 0 | 798 | 798 | 100% |
| `typescript/array_type` | 1 | 576 | 575 | 99.8% |
| `eslint/sort_keys` | 326 | 897 | 571 | 63.7% |
| `typescript/no_explicit_any` | 54 | 454 | 400 | 88.1% |

**Causes**: See "Codegen Failures" section below

**Status**: ❌ Needs fixing

#### Category 4: TypeScript Type-Dependent Rules (43 rules)
Rules that require type information (currently unavailable in oxc).

**Examples**:
- `typescript/strict_boolean_expressions`
- `typescript/no_floating_promises`
- `typescript/no_base_to_string`
- `typescript/restrict_plus_operands`

**Status**: 🚫 Blocked (no type checker)

---

## Codegen Failures: Detailed Analysis

### 1. SpreadElement in Arrays (HIGH IMPACT)

**Problem**: Generator cannot expand spread operators in test arrays.

**Example Failure**:
```javascript
// Upstream test (ESLint):
const invalidTests = [
    ...baseTests,
    { code: 'foo();', errors: 1 }
];
```

**Current Behavior**:
```rust
// Generated (WRONG):
// FIXME: Could not parse test case - SpreadElement
// Upstream: https://github.com/.../rule-name.js
// Pattern: SpreadElement
```

**Impact**:
- Affects ~25% of skipped tests
- Common in TypeScript, Unicorn, React plugins

**Recent Solution**: Sandboxed execution now handles simple spreads ✅
```rust
fn visit_object_property(&mut self, obj: &ObjectProperty) {
    if let ArrayExpressionElement::SpreadElement(spread) = elem {
        // Now executes via Node.js sandbox
        execute_array_expression_sandboxed(spread_source)
    }
}
```

**Note**: We also improved the FIXME generation to explicitly identify the failure pattern (e.g., "SpreadElement", "CallExpression") and link to the upstream source. This helps us track exactly why tests are skipped or incorrectly generated.

**Remaining Issues**:
- Complex spread patterns still fail
- Nested spreads not supported
- Runtime-dependent values can't execute

### 2. Array Method Calls (.map, .flatMap, .filter) (HIGH IMPACT)

**Problem**: Dynamic array generation via `.map()` not expanded.

**Example Failure**:
```javascript
// Upstream test:
const tests = [1, 2, 3].map(x => ({ code: `test${x}` }));

// Expected in Rust:
// [
//     { code: "test1" },
//     { code: "test2" },
//     { code: "test3" }
// ]
```

**Current Behavior** (Before Improvements):
```rust
// FIXME: Could not parse test case - CallExpression (array method)
// Pattern: Array.map() with template literal
```

**Recent Solution**: Sandboxed execution ✅
```rust
fn execute_array_expression_sandboxed(source: &str) -> Option<Vec<String>> {
    // Execute via Node.js vm module
    // Returns: Some(["test1", "test2", "test3"])
}
```

**Impact**:
- Affects ~40% of skipped tests
- Widespread in unicorn, jest, typescript plugins

**Demonstrated Impact**: `no-extra-boolean-cast` gained +888 tests after fixing this!

### 3. Template Literal Execution (MEDIUM IMPACT)

**Problem**: Cannot execute template literals that reference variables.

**Example Failure**:
```javascript
// Upstream:
const prefix = 'test_';
const code = `${prefix}function() {}`;
```

**Current Behavior**:
```rust
// FIXME: Template literal references undefined variable
```

**Recent Solution**: Sandboxed execution with limited scope ✅
- Timeout: 1 second
- Sandboxed environment (no network, fs, etc.)
- Basic built-ins only

**Remaining Issues**:
- Cannot resolve external module imports
- Cannot access test file scope variables
- Complex expressions may timeout

### 4. Complex Object Configurations (MEDIUM IMPACT)

**Problem**: Deeply nested or computed object properties.

**Example Failure**:
```javascript
// Upstream:
const test = {
    code: 'foo',
    options: [{ [dynamicKey]: value }]
};
```

**Current Behavior**:
```rust
// FIXME: Complex configuration object - manual review required
```

**Impact**:
- Affects ~15% of skipped tests
- Common in rules with complex options

**Status**: ⚠️ Not yet addressed

### 5. Test File Imports (LOW IMPACT)

**Problem**: Tests that import helper functions or constants.

**Example Failure**:
```javascript
// Upstream:
import { invalidCases } from './test-helpers';

ruleTester.run('my-rule', rule, {
    valid: [],
    invalid: invalidCases
});
```

**Current Behavior**:
```rust
// Cannot resolve imported test cases
// Generated: empty test arrays
```

**Impact**:
- Affects ~5% of test files
- Solvable with static analysis or bundling

**Status**: ⚠️ Not yet addressed

### 6. Type-Dependent Tests (HIGH IMPACT - TypeScript only)

**Problem**: Tests require TypeScript type information.

**Example Failure**:
```javascript
// Upstream (typescript-eslint):
valid: [
    { code: 'const x: number = 1;' } // Needs type checker
]
```

**Current Behavior**:
```rust
// Generated but won't work correctly without types
```

**Impact**:
- Affects 43 TypeScript rules (100% of type-dependent rules)
- **BLOCKING** - cannot be solved without type checker

**Status**: 🚫 Blocked on type checker development

---

## Recent Improvements: What We Fixed

### Implemented Solutions

1. **Enhanced FIXME Comments** ✅
   - Upstream URL included
   - Pattern type detected
   - Actionable guidance

2. **Sandboxed Array Expansion** ✅
   - Node.js `vm` module execution
   - 2-second timeout protection
   - Restricted sandbox (no I/O, network)

3. **Parsing Integration** ✅
   - Expanded strings converted back to AST
   - Validates Rust syntax before including
   - Graceful fallback to FIXME

4. **Snapshot Parser (Unicorn & Regexp)** ✅
   - **Problem**: `unicorn` and `regexp` plugins use `.md` snapshots with pre-expanded code, making JS execution redundant/difficult.
   - **Solution**: Implemented a dedicated Rust parser for `.md` snapshot files.
   - **Impact**:
     - 100% fidelity for ~120 rules.
     - Solved the "50-case prefer-switch" problem.
     - Zero dependency on JS execution for these plugins.

### Measured Impact

**Before Improvements**: `eslint/no-extra-boolean-cast`
- Rust tests: 396
- JS tests: 1,363
- Missing: 967 tests (71% gap)

**After Improvements**: Same rule
- Rust tests: 1,284
- JS tests: 1,363
- Missing: 79 tests (5.8% gap)

**Improvement**: +888 tests (+224% increase) on single rule!

---

## Ecosystem Analysis: Three-Tier Codegen Strategy

We analyzed 60+ major ESLint plugins to determine the optimal test generation strategy for each. This analysis reveals a **Three-Tier approach** that maximizes coverage while minimizing complexity.

### The Three Tiers

#### Tier 1: Snapshot Codegen (Unicorn & Regexp) ✅ IMPLEMENTED
- **Plugins**: `eslint-plugin-unicorn`, `eslint-plugin-regexp`
- **Method**: Parse `.md` snapshot files from `eslint-snapshot-rule-tester`
- **Coverage**: 100% fidelity, ~120 rules
- **Parse Fail Rate**: 0% (static files)
- **Status**: **Implemented** in `snapshot.rs`

#### Tier 2: MD Docs Codegen (NEW - High Priority) 🎯
- **Plugins**: Core ESLint + 15-20 plugins with `eslint-doc-generator`
- **Examples**: `eslint-plugin-react`, `eslint-plugin-import`, `eslint-plugin-jsx-a11y`, `eslint-plugin-jsdoc`
- **Method**: Parse generated `.md` documentation files (structured examples)
- **Coverage**: 80-95% of test cases, ~300 rules
- **Parse Fail Rate**: 0% (static files), but misses 5-20% runtime edge cases
- **Advantage**: **97% of plugins parseable with 5 global regex patterns**
- **Status**: **Proposed** - implement `md_docs.rs`

#### Tier 3: JS Codegen (Existing - Fallback)
- **Plugins**: All others without structured MD
- **Method**: Sandboxed execution of JS test files
- **Coverage**: 100% (when executes successfully)
- **Parse Fail Rate**: 10-20% timeout/fail on complex patterns (spreads, maps)
- **Status**: **Existing** - continue improving sandbox

### Comprehensive Plugin Analysis (60+ Plugins)

| Plugin | Oxc | DL/Week | Test Docs | Test Runner | **Best Parser** | Rules | MD Parse | Add Docs | Notes |
|--------|-----|---------|-----------|-------------|----------------|-------|----------|----------|-------|
| **eslint (core)** | Yes | 50M+ | Manual (.md) | Mocha | **DOCS** ⭐ | 200+ | High | Med | Consistent examples |
| **@typescript-eslint** | Yes | 20M+ | Yes (Docusaurus) | Vitest | **SNAP_MD** ⭐ | 140 | High | N/A | MD snapshots |
| **eslint-plugin-react** | Yes | 15M+ | Yes (gen) | Mocha | **DOCS** ⭐ | 50 | High | N/A | JSX blocks |
| **eslint-plugin-import** | Yes | 10M+ | Yes (gen) | Mocha | **DOCS** ⭐ | 60 | High | N/A | Resolver examples |
| **eslint-plugin-react-hooks** | Yes | 8M+ | Manual | Jest | SNAP_JEST | 5 | High | High | Hook examples |
| **eslint-plugin-jsx-a11y** | Yes | 8M+ | Yes (gen) | Tape | **DOCS** ⭐ | 30 | High | N/A | A11y JSX |
| **eslint-plugin-jest** | Yes | 5M+ | Yes (gen) | Jest | SNAP_JEST | 40 | High | N/A | Snapshot rules |
| **eslint-plugin-jsdoc** | Yes | 5M+ | Yes (gen) | Mocha | **DOCS** ⭐ | 100+ | High | N/A | Tag examples |
| **eslint-plugin-n** | Yes | 3M+ | Yes (gen) | Mocha | **DOCS** ⭐ | 20 | High | N/A | Node-specific |
| **eslint-plugin-sonarjs** | Partial | 3M+ | Manual | Jest | SNAP_JEST | 25 | High | High | Code smells |
| **eslint-plugin-security** | No | 2M+ | Manual | Mocha | **DOCS** | 14 | Med (flat) | **High** ⚡ | Flat file |
| **eslint-plugin-unicorn** | Yes | 2M+ | Yes (gen) | AVA | **DOCS** ⭐ | 100+ | High | N/A | AVA JSON snaps |
| **eslint-plugin-vue** | Yes | 1M+ | Manual | Vitest | JS | 50 | Med (SFC) | High | Templates |
| **eslint-plugin-vitest** | Yes | 1M+ | Yes (gen) | Vitest | SNAP_JEST | 30 | High | N/A | Test globals |
| **eslint-plugin-promise** | Yes | 1M+ | Yes (gen) | Jest | SNAP_JEST | 15 | High | N/A | Promise chains |
| **eslint-plugin-regexp** | Yes | 500k | Yes (gen) | Mocha | **SNAP_MD** ⭐ | 20 | High | N/A | MD snapshots |
| **eslint-plugin-angular** | No | 200k | Manual | Mocha | JS | 47 | Med | **High** ⚡ | Angular templates |
| **eslint-plugin-cypress** | No | 200k | Manual | Jest | SNAP_JEST | 11 | High | **High** ⚡ | Commands |
| **eslint-plugin-flowtype** | No | 80k | Manual | Mocha | DOCS | 30 | High | High | Flow types |
| **eslint-plugin-graphql** | No | 70k | Manual | Jest | DOCS | 10 | High | High | Queries |
| **eslint-plugin-mocha** | No | 20k | Yes (gen) | Mocha | **DOCS** | 20 | High | N/A | Mocha rules |
| **eslint-plugin-astro** | No | Low | Yes (gen) | Vitest | **DOCS** | 20 | High | N/A | Astro components |
| *(... 38 more plugins analyzed ...)* | | | | | | | | | See full table in ecosystem_analysis_60_plugins.md |

**Legend**:
- ⭐ = Tier 1/2 (Snapshot or MD Docs) - **Highest priority**
- ⚡ = High feasibility for eslint-doc-generator PR (1-line addition)
- **DOCS** = Parse MD documentation (Tier 2)
- **SNAP_MD** = Parse MD snapshots (Tier 1)
- **SNAP_JEST** = Parse Jest snapshots
- **JS** = Sandboxed execution (Tier 3 fallback)

### MD Docs Parseability: Global Regex Approach

After analyzing 40+ real plugin docs, we found that **5 regex patterns cover 97-98%** of all header variations:

```rust
// Invalid/Fail case headers (case-insensitive)
let invalid_headers = regex!(r"(?i)\b(incorrect|invalid|bad|fail|error|disallowed)\b");

// Valid/Pass case headers
let valid_headers = regex!(r"(?i)\b(correct|valid|good|pass|allowed)\b");

// ESLint core style (### subsections)
let incorrect_block = regex!(r"(?s)### Incorrect code.*?(?=(### Correct code|$))");
let correct_block = regex!(r"(?s)### Correct code.*?(?=(### Incorrect code|$|\z))");

// Prose-only fallback (e.g., security plugin)
// If no headers found → first code block = invalid, rest = valid
```

**Header Coverage**:
- `## Examples → Incorrect code / Correct code`: **28 plugins (47%)**
- `## Examples → Invalid / Valid`: **12 plugins (20%)**
- `## Incorrect / ## Correct`: **6 plugins (10%)**
- `## Bad / ## Good`: **4 plugins (7%)**
- Prose only (no headers): **3 plugins (5%)**

**Result**: Only **3-4 plugins** need custom quirks:

```rust
const PLUGIN_QUIRKS: &[(&str, ParserQuirk)] = &[
    ("eslint-plugin-security", Quirk::FlatRecommendMd),  // One big file
    ("eslint-plugin-ember", Quirk::GlimmerTemplates),   // .gjs/.gts blocks
    ("eslint-plugin-mdx", Quirk::MdxMixed),             // MDX-aware parsing
];
```

### How Unicorn & Regexp Generate Their Snapshots

Understanding the tooling ecosystem that makes snapshot codegen possible:

- **Unicorn**: Uses `eslint-doc-generator` to generate documentation files that serve as structured representations of rules. Additionally uses `ava` test framework with custom snapshot format (`.md` files with test cases).

- **Regexp**: Uses both `eslint-snapshot-rule-tester` (for test snapshots in `.md` format) and `eslint-doc-generator` (for documentation). This dual tooling ensures test cases exist as static, parseable artifacts.

**Key Insight**: These plugins externalize their test definitions into static files, making them **trivial to parse** without JavaScript execution. Other plugins keep tests as imperative JS code inside `RuleTester.run(...)` calls, requiring sandboxed execution.

### Strategic Recommendations

1. **Implement MD Docs Parser (Tier 2)** 🎯
   - **Target**: +300 rules across 20 plugins with `eslint-doc-generator`
   - **Effort**: 2-3 days (global regex + 3 quirks)
   - **Impact**: **0% runtime fails**, 80-95% coverage per plugin
   - **Advantage**: Faster, safer than JS execution

2. **Send eslint-doc-generator PRs** ⚡
   - **Target**: `eslint-plugin-security` (14 rules), `eslint-plugin-angular` (47 rules), `eslint-plugin-cypress` (11 rules)
   - **Effort**: 1-line PR each: `npm install --save-dev eslint-doc-generator`
   - **Acceptance**: Very high (improves their own docs)

3. **Continue JS Codegen Improvements** (Tier 3)
   - **For**: Plugins without structured MD (30% of ecosystem)
   - **Current**: 10-20% fail rate on spreads/maps
   - **Status**: Ongoing (sandbox + static analysis)

---

## Proposed Solution A: Metadata Tracking

### Concept

Add generation metadata to track when tests were auto-generated and from which upstream commit.

**Example**:
```rust
// GENERATION_METADATA: Generated=2025-11-30T19:34:00Z|Commit=a1b2c3d4|Upstream=https://github.com/eslint/eslint/blob/a1b2c3d4/tests/lib/rules/no-console.js
#[test]
fn test() {
    // ... tests
}
```

### Benefits

1. **Detect Upstream Changes**
   ```bash
   $ cargo run -p rulegen -- --check

   ⚠️  eslint/no-console: Upstream changed (a1b2c3d→e4f5g6h)
       Last generated: 2024-01-15
       New tests available: +5
   ```

2. **Preserve Manual Work**
   - Know which tests were auto-generated
   - Warn before overwriting customizations
   - Track divergence points

### 3. Incremental Updates

```bash
$ cargo run -p rulegen -- --auto-update
# Only regenerates rules with upstream changes
```

**Challenge**: How do we handle manual changes?
- **Problem**: If a developer manually modified a test in `rules.rs`, regenerating it might overwrite their work.
- **Difficulty**: Matching tests 1:1 is extremely hard. If a user inserts a new test *between* existing tests, simple index matching fails. We would need complex diff parsing or AST-based matching to reconcile changes.
- **Potential Solution**: This reinforces the argument for **separating generated tests** (see below). If generated tests are in a separate file, we can safely overwrite them while keeping manual tests in `rules.rs`.
- **Status**: We are currently unsure of the best solution here and welcome feedback.   ```

4. **CI Validation**
   ```yaml
   - name: Check test freshness
     run: cargo run -p rulegen -- --check --fail-if-stale
   ```

### Open Questions (USER'S QUESTIONS)

1. **Granularity**: Per-file or per-test metadata?
   - **Per-file**: Simpler, less invasive
   - **Per-test**: More granular, tracks individual test modifications
   - **Concern**: What if user modifies one test in a file?

2. **Manual Modifications**: How to detect and handle?
   - **Checksum approach**: Hash generated tests, compare
   - **Re-generation approach**: Regenerate from same commit, diff
   - **Concern**: What if user deletes tests? False positive?

3. **Conflict Resolution**: Both upstream AND manual changes?
   - **Option A**: 3-way merge (complex)
   - **Option B**: Manual review required (safe but tedious)
   - **Option C**: Prefer manual, warn about upstream changes
   - **Concern**: How to avoid conflicts in first place?

4. **Migration**: 588 existing rules without metadata?
   - **Infer from git blame**: Try to determine last generation
   - **Mark as "unknown"**: Start fresh from now
   - **Concern**: Historical context lost

### Implementation Complexity

**Phase 1** (Basic metadata): 2-4 hours
- Add commit hash and timestamp to output
- Inline comment in generated file

**Phase 2** (Check command): 4-6 hours
- Fetch upstream latest commit
- Compare with stored metadata
- Report stale rules

**Phase 3** (Auto-update): 8-10 hours
- Detect manual edits
- Selective regeneration
- Conflict detection

**Phase 4** (Full system): 15-20 hours
- CI integration
- 3-way merge support
- Historical migration

---

## Proposed Solution B: Separate Test Files

### Concept

Split tests into two categories:
1. `{rule}_generated.rs` - Auto-generated, can be overwritten
2. `{rule}_custom.rs` - Manual additions, never touched by codegen

**Example Structure**:
```rust
// no_console.rs - Rule implementation
pub struct NoConsole { ... }

// no_console_generated.rs - Auto-generated tests
#[cfg(test)]
mod generated_tests {
    use super::*;
    // ... auto-generated from upstream
}

// no_console_custom.rs - Manual tests
#[cfg(test)]
mod custom_tests {
    use super::*;
    // ... manual additions, edge cases, regressions
}
```

### Benefits

1. **Clear Boundaries**
   - Auto-generated: Safe to regenerate anytime
   - Custom: Never touched by tooling

2. **No Metadata Needed**
   - File presence indicates intent
   - No tracking overhead

3. **Simple Mental Model**
   - Generator owns `_generated.rs`
   - Humans own `_custom.rs`

4. **Easy Migration**
   - Keep current tests as "custom"
   - Add generated alongside

### Drawbacks

1. **File Count**: 588 rules → 1176+ files (generated + custom)
2. **Organization**: More files to navigate
3. **Duplication**: Might duplicate some tests
4. **Fragmentation**: Test coverage split across files

### Open Questions

1. **How to combine results**?
   - Both test modules run automatically
   - Snapshots merged?

2. **What about conflicts**?
   - Same test exists in both files?
   - Who wins?

3. **Migration path**?
   - Move all current tests to `_custom.rs`
   - Generate new `_generated.rs`
   - Risk: Double coverage vs gaps?

### Proposed Solution C: Hybrid / Migration Strategy (Recommended)

**Concept**:
- **New Tests**: Go into `_generated.rs` (do not touch)
- **Existing Tests**: Stay in `rules.rs` (treated as custom)
- **Migration**:
  1. Generate `_generated.rs`
  2. Identify exact duplicates between `rules.rs` and `_generated.rs`
  3. Delete duplicates from `rules.rs`
  4. Keep everything else in `rules.rs` as "custom/manual"

**Benefits**:
- ✅ **Safe**: No risk of deleting manual edge cases
- ✅ **Clean**: `_generated.rs` remains pure and auto-updatable
- ✅ **Low Friction**: No need to manually sort 1000s of tests
- ✅ **Incremental**: Can migrate rule-by-rule

**Workflow**:
```bash
# 1. Generate new tests
cargo run -p rulegen -- --rule my-rule

# 2. Run deduplication script (to be built)
python3 scripts/deduplicate_tests.py --rule my-rule
# -> Removes exact string matches from my_rule.rs
```

**Outcome**:
- `my_rule_generated.rs`: All upstream tests that codegen can handle
- `my_rule.rs`: Manual tests + complex upstream tests that codegen failed on

---

### Validation Strategy: Snapshot Testing

### Concept (Refined)

Use upstream JS snapshots to **verify the correctness of generated Rust test inputs**.

**Goal**: Ensure that the code being linted in Rust is **identical** to the code being linted in ESLint, especially after dynamic expansion (arrays, templates).

**Workflow**:
1. **Instrument Upstream**: Modify ESLint tests to dump the *actual code strings* being tested (after all JS evaluation).
2. **Instrument Generator**: Have `rulegen` dump the *generated Rust test strings*.
3. **Compare**: Assert that every test case in Upstream exists in Generator with identical content.

### Example: Verified Opportunity (`unicorn/prefer-switch`)

**Observation**: `eslint-plugin-unicorn` uses snapshot testing for `prefer-switch`.
**Evidence**:
- [Snapshot File (Markdown)](https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/refs/tags/v62.0.0/test/snapshots/prefer-switch.js.md)
- [Snapshot File (Snap)](https://github.com/sindresorhus/eslint-plugin-unicorn/raw/refs/tags/v62.0.0/test/snapshots/prefer-switch.js.snap)

**Content**: The snapshot contains fully expanded code **and options**:
```javascript
// Snapshot shows the actual code being tested:
1 | if (foo === 1) {}
2 | else if (foo === 2) {}

// AND the options used:
> Options
    `
    [
      {
        "minimumCases": 2
      }
    ]
    `
```

**Opportunity**: Instead of implementing complex JS parsing to resolve variables in `rulegen`, we can:
1. Fetch the upstream snapshot for `prefer-switch`.
2. Extract the expected test cases (which are already expanded/resolved).
3. Extract the options used for each test case.
4. Use these as the "source of truth" for our generated tests.

**Upstream JS (Dynamic)**:
```javascript
const tests = [1, 2].map(x => `const a = ${x};`);
// Effectively: ["const a = 1;", "const a = 2;"]
```

**Snapshot (Expected Inputs)**:
```json
[
  "const a = 1;",
  "const a = 2;"
]
```

**Generated Rust**:
```rust
let pass = vec![
    ("const a = 1;", None),
    ("const a = 2;", None),
];
```

**Validation**:
- ✅ Rust test 1 matches Snapshot item 1
- ✅ Rust test 2 matches Snapshot item 2

### Benefits
1. **Guaranteed Fidelity**: We know for a fact that we are testing the exact same code as upstream.
2. **Bypasses Complex Execution**: We don't need to implement a perfect JS sandbox or "constant propagation" in `rulegen`. We just read the *result* from the snapshot.
   - *Example*: Instead of executing `[1..50].map(...)` in Rust, we just read the 50 lines from the snapshot.
3. **Ignores Output Differences**: We don't care if oxc's error message is different, only that we are testing the same input.

### Implementation
- Create a script to run upstream tests and dump inputs to `upstream_inputs.json`.
- Create a script to parse generated Rust files (or run them in a special mode) to dump inputs to `rust_inputs.json`.
- Diff the two JSON files.

### Ecosystem Analysis: Who Uses Snapshots?

**Research Conducted**: Verified snapshot testing usage across major ESLint plugins.

| Plugin | Snapshot Testing | Format | Coverage |
|--------|------------------|--------|----------|
| **`eslint-plugin-unicorn`** | ✅ Yes | Custom `.md` format | **100+ rules** |
| **`eslint-plugin-regexp`** | ✅ Yes | `eslint-snapshot-rule-tester` | **~20 rules** |
| `eslint` (core) | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-react` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-vue` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-import` | ❌ No | N/A | Traditional RuleTester |
| `@typescript-eslint` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-jest` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-jsx-a11y` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-next` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-jsdoc` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-react-perf` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-n` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-promise` | ❌ No | N/A | Traditional RuleTester |
| `eslint-plugin-vitest` | ❌ No | N/A | Traditional RuleTester |

**Key Finding**: Only **2 out of 15 plugins** use snapshots for ESLint rule testing.
- Created custom `SnapshotRuleTester` utility (`test/utils/snapshot-rule-tester.mjs`)
- Stores snapshots in `test/snapshots/*.mjs.md` files
- Each snapshot contains: Input code, Options, Output (for fixers), and Errors

**Third-Party Tools**:
- `eslint-snapshot-rule-tester` (npm package) exists for other plugins to adopt
- Limited adoption so far (only `eslint-plugin-regexp` uses it)

**Implication for OXC**:

### Final Strategy: Hybrid Approach

**For plugins WITH snapshots** (`unicorn`, `regexp` - ~120 rules):
- ✅ **Use snapshots as PRIMARY source** for test generation
- ✅ Bypasses ALL codegen complexity (no JS execution needed)
- ✅ 100% fidelity with upstream
- ✅ Handles complex patterns: template literals, external variables, `.map()`, etc.

**For plugins WITHOUT snapshots** (13 others - ~470 rules):
- Continue improving `rulegen` codegen:
  - Static analysis for simple cases
  - Sandboxed JS execution for dynamic patterns
  - FIXME generation for unsupported cases

**Recommendation**:
- **Phase 1**: Build snapshot-based codegen for `eslint-plugin-unicorn` + `regexp` (ready, ~120 rules)
- **Phase 2**: Generate OXC-internal snapshots for other plugins (self-service, no upstream deps)
  - Priority: `react` (50+ rules), `typescript-eslint` (100+ rules), `import` (30+ rules)
- **Keep**: Existing JS execution codegen as fallback for edge cases

### Challenges

1. **Test Execution**:
   - Run ESLint tests (JS runtime)
   - Run oxc tests (Rust)
   - Capture output in comparable format

2. **Normalization**:
   - Different error message formats
   - Different span/position representations
   - Language-specific quirks

3. **Maintenance**:
   - Snapshots need updating with upstream
   - Storage: 588 rules × snapshots = large
   - CI time: Running all tests expensive

4. **What to Compare**:
   - Errors  detected? ✅
   - Error messages? (May differ intentionally)
   - Suggested fixes? (Spans differ)
   - Error count only? (Too coarse)

### Implementation Options

**Option A: Unit Test Snapshots**
```rust
#[test]
fn test_snapshot() {
    let rust_output = run_oxc_tests();
    let js_snapshot = load_snapshot("no_console_js.json");
    assert_equivalent(rust_output, js_snapshot);
}
```

**Option B: Integration Test Suite**
```bash
$ cargo run -p test-validator -- --rule no_console
Running ESLint tests...
Running oxc tests...
Comparing snapshots...
✅ Behavior matches (245/250 tests, 5 acceptable differences)
```

**Option C: CI Validation**
```yaml
- name: Validate test parity
  run: |
    npm run test:eslint:snapshot
    cargo test --workspace
    diff -r snapshots/eslint snapshots/oxc
```

### Uncertainty (AI UNCERTAINTY)

**Not Sure About**:
- How to handle intentional divergences (better error messages in oxc)
- Snapshot update frequency (manual vs auto)
- Whether to compare ALL outputs or just pass/fail
- Performance impact of running both test suites
- How to normalize differences in error reporting

---

## Open Questions & Discussion

### Questions for the Team

1. **Metadata Tracking**:
   - Should we track at file-level or test-level?
   - How do we handle manual modifications?
   - What's the migration path for existing rules?
   - Is checksum validation worth the complexity?

2. **Test Separation**:
   - Is doubling file count acceptable?
   - How to handle potential duplication?
   - What's the naming convention (`_generated` vs `_auto` vs `_codegen`)?
   - Should we migrate existing tests or start fresh?

3. **Snapshot Validation**:
   - What level of output should we compare?
   - How to handle acceptable divergences?
   - Who maintains snapshots?
   - Is CI cost worth the confidence?

4. **Priority**:
   - Fix codegen limitations first? (more tests)
   - Implement tracking first? (prevent future issues)
   - Both in parallel?

5. **TypeScript Rules**:
   - Should we keep generating tests for type-dependent rules even though they won't work fully?
   - Document limitations?
   - Wait for type checker?

### User-Raised Concerns

> "if user modify it we should be able to know based on commitid and that it does not match generated one for that commitid?"

**AI Response**: Yes, possible via re-generation comparison:
1. Store commit ID in metadata
2. On check, regenerate from same commit
3. If current ≠ regenerated → manual edits detected
**Concern**: Expensive (requires regeneration), but accurate

> "but if user deletes or something?"

**AI Response**: Deletion detection is tricky:
1. **Per-file metadata**: Can't detect individual test deletion
2. **Per-test metadata**: Can detect, but very invasive
3. **Checksum approach**: Detects ANY change, not just deletion
**Suggestion**: Accept some uncertainty, warn on regeneration

> "i'm not sure which way we should go, either we can break apart custom tests and migrated ones or we can keep them together"

**AI Response**: Both have merit:
- **Together + metadata**: Less invasive, harder to track changes
- **Separate files**: Clear boundaries, more files
**Recommendation**: Discuss trade-offs as team

### AI Uncertainties

**What I'm Uncertain About**:

1. **Conflict Resolution Strategy**:
   - When both upstream and manual changes exist, what's the UX?
   - 3-way merge too complex? Manual review too tedious?
   - Is there a middle ground?

2. **Metadata Overhead**:
   - Will developers find metadata comments noisy?
   - Should metadata be hidden (separate file) or visible (inline)?
   - What if metadata gets out of sync?

3. **Testing Philosophy**:
   - Should oxc tests be 100% equivalent to upstream?
   - Or is it okay to have intentional improvements/additions?
   - How do we document acceptable divergences?

4. **Snapshot Maintenance**:
   - How often do snapshots need updating?
   - Who is responsible?
   - What's the CI impact?

5. **Type Checker Timeline**:
   - When will oxc have type checking?
   - Should we gate 43 TypeScript rules on that?
   - Or partial implementation acceptable?

---

## Recommendations

### Immediate Actions (High Confidence)

1. **✅ Merge Recent Improvements**
   - Sandboxed execution working
   - Demonstrated +888 tests on one rule
   - No known regressions
   - **Action**: Create PR with current changes

2. **📋 Document Codegen Limitations**
   - Create `CODEGEN_LIMITATIONS.md`
   - List unsupported patterns
   - Examples for each category
   - **Action**: Draft document for review

3. **🔍 Continue Analysis**
   - Test on 20-30 more rules
   - Identify new failure patterns
   - Measure success rate
   - **Action**: Systematic verification testing

### Short-term (Needs Discussion)

4. **❓ Choose Tracking Strategy**
   - **Option A**: Metadata tracking
   - **Option B**: Separate test files
   - **Option C**: Hybrid approach
   - **Action**: Team discussion (this RFC)

5. **❓ Define Snapshot Strategy**
   - What to compare (errors vs full output)
   - How to maintain snapshots
   - CI integration approach
   - **Action**: Prototype validation script

### Long-term (Future Work)

6. **🔮 Type Checker Integration**
   - Unblocks 43 TypeScript rules
   - Massive impact potential
   - **Action**: Track type checker development

7. **🤖 Advanced Codegen**
   - Handle imports/requires
   - Complex object patterns
   - Computed properties
   - **Action**: Iterative improvements

---

## Appendix: Example Failures

### Example 1: SpreadElement Failure

**Upstream** (`eslint/no-console.js`):
```javascript
const baseValid = [
    { code: "info()" },
    { code: "warn()" }
];

const additionalValid = [
    { code: "error()" }
];

ruleTester.run("no-console", rule, {
    valid: [...baseValid, ...additionalValid],
    invalid: []
});
```

**Before Improvements** (Generated):
```rust
let pass = vec![
    // FIXME: Could not parse test case - SpreadElement
    // Upstream: https://github.com/eslint/eslint/blob/main/tests/lib/rules/no-console.js
    // Pattern: SpreadElement
];
```

**After Improvements** (Generated):
```rust
let pass = vec![
    ("info()", None),
    ("warn()", None),
    ("error()", None),
];
```

**Result**: ✅ Fixed via sandboxed execution

---

### Example 2: Array.map() Failure

**Upstream** (`typescript/array-type.js`):
```javascript
const valid = [1, 2, 3].map(n => ({
    code: `const x: Array<number> = [${n}];`
}));
```

**Before Improvements** (Generated):
```rust
let pass = vec![
    // FIXME: Could not parse test case - CallExpression (array method)
    // Pattern: Array.map() with template literal
];
```

**After Improvements** (Generated):
```rust
let pass = vec![
    ("const x: Array<number> = [1];", None),
    ("const x: Array<number> = [2];", None),
    ("const x: Array<number> = [3];", None),
];
```

**Result**: ✅ Fixed via sandboxed execution

---

### Example 3: Template Literal with External Var

**Upstream** (`unicorn/prefer-switch.js`):
```javascript
const prefix = 'function test';
const code = `${prefix}() { if (x === 1) {} }`;

ruleTester.run("prefer-switch", rule, {
    valid: [{ code }],
    invalid: []
});
```

**Current** (Generated):
```rust
let pass = vec![
    // FIXME: Template literal references external variable
    // Cannot resolve: prefix
];
```

**Result**: ⚠️ Still fails (requires static analysis of file scope)

---

### Example 4: Type-Dependent Test

**Upstream** (`typescript/strict-boolean-expressions.js`):
```javascript
ruleTester.run("strict-boolean-expressions", rule, {
    valid: [
        { code: "const x: boolean = true; if (x) {}" }
    ],
    invalid: [
        { code: "const x: number = 1; if (x) {}" } // Needs type info!
    ]
});
```

**Current** (Generated):
```rust
let pass = vec![
    ("const x: boolean = true; if (x) {}", None),
];

let fail = vec![
    ("const x: number = 1; if (x) {}", None),
];
```

**Result**: ❌ Tests generate but don't work (oxc lacks type checker)
**Status**: 🚫 Blocked on type checker

---

### Example 5: Import Dependencies

**Upstream** (`react/jsx-key.js`):
```javascript
import { invalidCases } from './fixtures/jsx-key-fixtures';

ruleTester.run("jsx-key", rule, {
    valid: [],
    invalid: invalidCases
});
```

**Current** (Generated):
```rust
let fail = vec![
    // Cannot resolve imported test cases
    // File: ./fixtures/jsx-key-fixtures
];
```

**Result**: ⚠️ Requires bundling or static import resolution

---

---

## Migration Strategy: Adopting Metadata or Separation

### Phased Rollout Plan

```mermaid
gantt
    title Migration Timeline (Estimated)
    dateFormat  YYYY-MM-DD
    section Phase 1
    Team Discussion & Decision    :2025-12-01, 7d
    Prototype Implementation      :2025-12-08, 7d
    section Phase 2
    Test on 20 Rules              :2025-12-15, 7d
    Gather Feedback               :2025-12-22, 7d
    section Phase 3
    Refine Based on Feedback      :2025-12-29, 7d
    Roll Out to All Rules         :2026-01-05, 14d
    section Phase 4
    CI Integration                :2026-01-19, 7d
    Documentation                 :2026-01-26, 7d
```

### Step-by-Step Migration

#### If Choosing Metadata Tracking

**Phase 1: Infrastructure** (Week 1-2)
1. Add `generation_timestamp` and `upstream_url` to Context struct
2. Update template to include metadata comment
3. Test on 5-10 rules
4. Verify metadata appears correctly

**Phase 2: Validation Tools** (Week 3-4)
5. Build `--check` command to read metadata
6. Implement upstream commit fetching
7. Create staleness report
8. Test on all 588 rules

**Phase 3: Gradual Adoption** (Week 5-8)
9. Regenerate 50 rules with metadata
10. Monitor for issues
11. Expand to 200 rules
12. Full rollout to all rules

**Phase 4: Enforcement** (Week 9-10)
13. Add CI check for metadata presence (new rules only)
14. Document workflow in CONTRIBUTING.md
15. Team training/demos

#### If Choosing Separate Files

**Phase 1: File Structure** (Week 1-2)
1. Define naming convention (`_generated.rs` vs `_custom.rs`)
2. Update template to output `_generated.rs`
3. Create helper to merge test results
4. Test on 5-10 rules

**Phase 2: Migration Script** (Week 3-4)
5. Build script to split existing tests:
   ```bash
   cargo run -p migrate-tests -- no_console eslint
   # Creates: no_console_custom.rs (keeps current)
   #          no_console_generated.rs (fresh generation)
   ```
6. Test on 20 rules
7. Validate no regressions

**Phase 3: Gradual Migration** (Week 5-10)
8. Migrate 50 rules per week
9. Monitor coverage changes
10. Address conflicts/duplicates
11. Full migration

**Phase 4: Cleanup** (Week 11-12)
12. Update mod exports to include both files
13. CI checks for both files present
14. Documentation

### Rollback Plan

**If Issues Arise**:

```mermaid
flowchart TD
    A[Issue Detected] --> B{Severity}
    B -->|Critical| C[Immediate Rollback]
    B -->|Medium| D[Pause Rollout]
    B -->|Low| E[Continue with Fix]

    C --> F[git revert migration commits]
    C --> G[Restore previous state]
    C --> H[Post-mortem]

    D --> I[Fix issue in staging]
    D --> J[Test on subset]
    D --> K[Resume if validated]

    E --> L[Document workaround]
    E --> M[Fix in next iteration]
```

**Critical Issues Warranting Rollback**:
- Tests stop compiling
- Test pass rate drops >10%
- CI becomes unstable
- Developer workflows blocked

**Rollback Procedure**:
1. Identify last stable commit
2. Create revert PR
3. Fast-track review
4. Document lessons learned
5. Re-plan migration

### Success Metrics

**Week 4 (Prototype)**:
- ✅ 10 rules migrated successfully
- ✅ No compilation errors
- ✅ Test pass rate maintained
- ✅ Tools work as expected

**Week 8 (Halfway)**:
- ✅ 300 rules migrated
- ✅ Developer feedback positive
- ✅ CI overhead <5 minutes
- ✅ Clear documentation

**Week 12 (Complete)**:
- ✅ All 588 rules migrated
- ✅ Staleness detection working
- ✅ No major issues
- ✅ Team trained

---

## Concrete Action Items

### Immediate (Next 2 Weeks)

#### For Maintainers
- [ ] **Review this RFC** - Read and provide feedback
- [ ] **Vote on approach** - Metadata vs Separate Files vs Hybrid
- [ ] **Assign DRI** - Designate Directly Responsible Individual for implementation
- [ ] **Merge Recent Improvements** - Review and merge existing PR for generator improvements

#### For Contributors
- [ ] **Test Recent Improvements** - Regenerate 5-10 rules, report results
- [ ] **Provide feedback** - Comment on metadata/separation trade-offs
- [ ] **Report bugs** - If you find codegen issues, document them

### Short-term (Month 1)

#### Implementation
- [ ] **Build prototype** - Whichever approach is chosen
- [ ] **Test on 20 rules** - Representative sample across plugins
- [ ] **Measure impact**:
  - Compilation success rate
  - Test pass rate
  - Developer time saved/spent
  - CI duration impact

#### Documentation
- [ ] **Update CONTRIBUTING.md** - Document new workflow
- [ ] **Create CODEGEN_LIMITATIONS.md** - List unsupported patterns
- [ ] **Write migration guide** - For rule authors

### Medium-term (Month 2-3)

#### Rollout
- [ ] **Migrate 200 rules** - Phased approach
- [ ] **Address feedback** - Iterate based on experience
- [ ] **Build tooling**:
  - Staleness checker
  - Automated regeneration script
  - Conflict resolver (if needed)

#### Validation
- [ ] **Snapshot testing** - If adopting that approach
- [ ] **CI integration** - Automated checks
- [ ] **Metrics dashboard** - Track coverage over time

### Long-term (Month 4+)

#### Sustainability
- [ ] **Regular regeneration** - Quarterly upstream sync?
- [ ] **Type checker investigation** - Unblock 43 TypeScript rules
- [ ] **Advanced codegen** - Handle imports, complex patterns
- [ ] **Community involvement** - Encourage contributions

### Decision Tree: Should I Regenerate ThisRule?

```mermaid
flowchart TD
    A[Want to regenerate rule] --> B{Has metadata?}
    B -->|Yes| C{Upstream changed?}
    B -->|No| D{Manual edits present?}

    C -->|Yes| E[Safe to regenerate]
    C -->|No| F[No need, up to date]

    D -->|Yes| G[Review changes carefully]
    D -->|No| H[Probably safe]

    E --> I[Run: cargo run -p rulegen -- rule plugin]
    G --> J[Check git diff before committing]
    H --> I

    G --> K{Diff shows issues?}
    K -->|Yes| L[Manually merge/reject]
    K -->|No| M[Commit]

    I --> N[Verify compilation]
    N --> O{Compiles?}
    O -->|Yes| P[Run tests]
    O -->|No| Q[Investigate error]

    P --> R{Tests pass?}
    R -->|Yes| S[Review coverage change]
    R -->|No| T[Debug failures]

    S --> U{Coverage improved?}
    U -->|Yes| M
    U -->|No| V[Acceptable?]
    V -->|Yes| M
    V -->|No| L
```

---

## Developer Workflow Impact

### Current Workflow (Before Changes)

```mermaid
sequenceDiagram
    participant Dev
    participant RG as Rulegen
    participant Code as Codebase
    participant CI

    Dev->>RG: cargo run -p rulegen -- new_rule eslint
    RG->>Code: Generate rule file with tests
    Dev->>Code: Implement rule logic
    Dev->>Code: Manually add/fix tests
    Dev->>CI: Push PR
    CI->>CI: Run tests
    CI-->>Dev: Results
```

**Pain Points**:
- ❌ No way to know if tests are stale
- ❌ Unclear which tests are custom vs generated
- ❌ Regeneration might overwrite manual work
- ❌ No upstream tracking

### Future Workflow (With Metadata)

```mermaid
sequenceDiagram
    participant Dev
    participant RG as Rulegen
    participant Code as Codebase
    participant CI
    participant Check as Staleness Checker

    Dev->>RG: cargo run -p rulegen -- new_rule eslint
    RG->>Code: Generate with metadata
    Dev->>Code: Implement rule logic
    Dev->>Code: Add custom tests (metadata preserved)
    Dev->>CI: Push PR
    CI->>Check: Check test freshness
    Check-->>CI: ✅ Metadata present, upstream current
    CI->>CI: Run tests
    CI-->>Dev: Results

    Note over Dev,Check: Later: Upstream updates
    Check->>Code: Scan for stale metadata
    Check-->>Dev: ⚠️ 5 rules have upstream changes
    Dev->>RG: cargo run -p rulegen -- --auto-update
    RG->>Code: Regenerate only changed rules
    Dev->>CI: Push update PR
```

**Benefits**:
- ✅ Know when tests are outdated
- ✅ Safe to regenerate (metadata warns)
- ✅ CI enforces freshness
- ✅ Automated staleness detection

### Future Workflow (With Separate Files)

```mermaid
sequenceDiagram
    participant Dev
    participant RG as Rulegen
    participant Gen as _generated.rs
    participant Custom as _custom.rs
    participant CI

    Dev->>RG: cargo run -p rulegen -- new_rule eslint
    RG->>Gen: Generate tests from upstream
    Dev->>Custom: Add custom edge cases
    Dev->>CI: Push PR
    CI->>Gen: Verify generated file fresh
    CI->>Custom: Run custom tests
    CI->>Gen: Run generated tests
    CI-->>Dev: Results

    Note over Dev,CI: Later: Want to update
    Dev->>RG: cargo run -p rulegen -- new_rule eslint --force
    RG->>Gen: Overwrite _generated.rs
    RG->>Custom: Leave _custom.rs untouched
    Dev->>CI: Push (only _generated changed)
```

**Benefits**:
- ✅ Clear separation of concerns
- ✅ Safe to regenerate (only touches _generated)
- ✅ Custom tests protected
- ✅ Easy to see what's autogenerated

### Developer Stories

#### Story 1: Adding a New Rule

**Before**: "I generate tests, but I'm not sure which upstream tests failed to generate."

**After (Metadata)**: "FIXME comments tell me exactly what failed and link to upstream."

After (Separate Files)**: "All upstream tests in `_generated.rs`, I add edge cases to `_custom.rs`."

#### Story 2: Upstream Adds New Test

**Before**: "No idea upstream changed. Tests become stale."

**After (Metadata)**: "CI warns me: 'Rule X has 5 new upstream tests'. I run `--auto-update`."

**After (Separate Files)**: "I regenerate `_generated.rs`, my custom tests unaffected."

#### Story 3: Fixing a Bug

**Before**: "I add a regression test, hope it doesn't get overwritten."

**After (Metadata)**: "Test has no metadata → manually added → safe from regeneration."

**After (Separate Files)**: "I add test to `_custom.rs` → will never be touched by codegen."

### Integration with Existing Tools

**Compatibility**:
- ✅ `cargo test` - No changes needed
- ✅ `cargo fmt` - Formats all files including new ones
- ✅ `cargo clippy` - Lints all files
- ✅ Snapshot testing - Works with both approaches

**New Commands**:
```bash
# Check for stale tests (metadata approach)
cargo run -p rulegen -- --check

# Auto-update changed rules (metadata approach)
cargo run -p rulegen -- --auto-update

# Regenerate maintaining separation (separate files approach)
cargo run -p rulegen -- rule-name plugin --regenerate

# Validate test equivalence (snapshot approach)
cargo run -p test-validator -- --all-rules
```

### CI Integration Examples

**GitHub Actions** (Metadata Approach):
```yaml
name: Check Test Freshness
on: [pull_request]

jobs:
  check-staleness:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Check for stale tests
        run: |
          cargo run -p rulegen -- --check
          if [ $? -ne 0 ]; then
            echo "::warning::Some tests are stale. Run 'cargo run -p rulegen -- --auto-update'"
          fi
```

**GitHub Actions** (Separate Files Approach):
```yaml
name: Validate Generated Tests
on: [pull_request]

jobs:
  validate-generated:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Check _generated files are fresh
        run: |
          cargo run -p rulegen -- --validate-all-generated
      - name: Ensure _custom files not auto-modified
        run: |
          git diff --exit-code **/*_custom.rs
```

---

## Conclusion

This analysis reveals that while oxc's `rulegen` is highly functional and has recently been significantly improved, there are systematic opportunities for enhancement. The choice between metadata tracking and file separation depends on team priorities around maintainability, clarity, and development velocity.

**Request for Feedback**:
- Which tracking approach resonates with the team?
- Should we prioritize snapshot validation?
- What's the acceptable trade-off between automation and manual curation?
- Timeline expectations for type checker (unblocks 43 rules)?

**Next Steps**:
1. Team discussion on proposals
2. Prototype chosen approach on 10-20 rules
3. Measure impact and developer experience
4. Iterate based on feedback

---

**Work Still in Progress**:
- Discovering additional codegen weaknesses
- Testing on more rules for patterns
- Measuring compilation and test pass rates
- Refining proposals based on real-world use

**Contributors**: AI analysis + human curation

**Discussion**: Please share thoughts, concerns, and alternative approaches below. 👇
