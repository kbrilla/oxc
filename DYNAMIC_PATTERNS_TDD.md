# Dynamic JS Pattern Catalog (TDD Approach)

## Goal
Document ALL dynamic JavaScript patterns found in ESLint plugin tests across 15 plugins.
For each pattern: Write test cases FIRST, implement static analysis, fall back to JS execution only if needed.

## Pattern Categories

### Category 1: Template Literals
**Pattern**: `` `code ${variable}` ``
**Complexity**: Requires variable resolution

#### Test Cases to Write:
1. Simple substitution: `` `if (${foo})` `` where `foo = "x === 1"`
2. External variable: `const prefix = "function"; `${prefix} foo() {}`
3. Nested templates: `` `${`${inner}`}` ``
4. Array in template: `` `${[1,2,3].join(",")}` ``

#### Static Analysis Approach:
- Parse variable declarations in same scope
- Track assignments
- Substitute values if constant
- **Fail gracefully**: If not constant → FIXME or JS execution

#### TDD Steps:
- [ ] Write tests for each case above
- [ ] Implement constant propagation
- [ ] Verify tests pass
- [ ] Add JS execution fallback for complex cases

---

### Category 2: Array Methods
**Pattern**: `[...].map()`, `.flatMap()`, `.reduce()`, `.filter()`
**Complexity**: Requires executing array transformations

#### Test Cases to Write:
1. Simple map: `[1, 2, 3].map(x => \`case \${x}\`)`
2. Range generation: `Array.from({length: 50}, (_, i) => i + 1).map(...)`
3. FlatMap: `[[1, 2], [3, 4]].flatMap(arr => arr.map(...))`
4. Filter + map: `[1,2,3,4,5].filter(x => x > 2).map(...)`

#### Static Analysis Approach:
- Detect literal arrays: `[1, 2, 3]`
- Detect `Array.from({length: N})`
- **Simple cases only**: Literal arrays with literal elements
- **Complex cases**: JS execution

#### TDD Steps:
- [ ] Write tests for literal arrays
- [ ] Implement static array evaluation
- [ ] Write tests for complex cases
- [ ] Implement JS execution fallback

---

### Category 3: Spread Operators
**Pattern**: `[...array1, ...array2]`
**Complexity**: Requires array concatenation

#### Test Cases to Write:
1. Simple spread: `[...baseTests, customTest]`
2. Multiple spreads: `[...base, ...extra, ...more]`
3. Spread with map: `[...base.map(...)]`

#### Static Analysis Approach:
- Detect literal arrays being spread
- Concatenate if all literals
- **Fallback**: JS execution for non-literals

---

### Category 4: Ternary/Conditional Expressions
**Pattern**: `condition ? valueA : valueB`
**Complexity**: Requires boolean evaluation

#### Test Cases to Write:
1. Simple: `isStrict ? strictTests : normalTests`
2. Nested: `a ? (b ? c : d) : e`
3. With array: `enabled ? tests : []`

#### Static Analysis Approach:
- Evaluate if condition is constant (true/false literal)
- **Fallback**: Keep both branches or JS execution

---

### Category 5: String Concatenation
**Pattern**: `"prefix" + variable + "suffix"`
**Complexity**: Requires variable resolution

#### Test Cases to Write:
1. Literal only: `"foo" + "bar"`
2. With variable: `prefix + "bar"` where `prefix = "foo"`
3. Complex: `a + b + c`

#### Static Analysis Approach:
- Evaluate if all parts are string literals
- Track constant string variables
- **Fallback**: FIXME if non-constant

---

### Category 6: Object Property Access
**Pattern**: `obj.prop`, `obj['prop']`, `obj[dynamicKey]`
**Complexity**: May require object tracking

#### Test Cases to Write:
1. Literal object: `{a: 1, b: 2}.a`
2. Computed literal: `obj['key']` where obj is known
3. Dynamic: `obj[variable]`

#### Static Analysis Approach:
- Simple property access on literals only
- **Fallback**: JS execution for dynamic access

---

### Category 7: Function Calls
**Pattern**: `someFunction()`, `Math.max(1, 2)`, custom functions
**Complexity**: Requires function evaluation

#### Test Cases to Write:
1. Built-ins: `Math.max(1, 2, 3)`
2. Array: `Array(5).fill(0)`
3. Custom: `generateTest()`

#### Static Analysis Approach:
- Whitelist safe built-ins (Math.*, Array.*))
- **Fallback**: JS execution or FIXME for custom functions

---

## Implementation Strategy

### Phase 1: Write ALL Tests (TDD)
For each pattern category above:
1. Create test file: `test_pattern_<category>.py`
2. Define input patterns
3. Define expected output (static analysis result)
4. Tests should FAIL initially

### Phase 2: Static Analysis Implementation
For each pattern:
1. Implement simplest cases first (literal-only)
2. Run tests, iterate until passing
3. Document limitations

### Phase 3: JS Execution Fallback
For cases where static analysis can't work:
1. Use existing sandbox
2. Add safety checks
3. Generate FIXME if fails

### Phase 4: Validation
Run on all 588 rules:
1. Count how many use each pattern
2. Measure static analysis success rate
3. Document remaining gaps

## Pattern Priority (by frequency)

To be filled in after analyzing all plugins:
- [ ] Template literals: ??? rules
- [ ] Array methods: ??? rules
- [ ] Spread operators: ??? rules
- [ ] Ternary: ??? rules
- [ ] String concat: ??? rules
- [ ] Object access: ??? rules
- [ ] Function calls: ??? rules

## Next Steps

1. **Immediate**: Run `analyze_dynamic_tests.py` to count pattern frequency
2. **Then**: Prioritize by frequency
3. **TDD**: Write tests for top 3 patterns
4. **Implement**: Static analysis for those patterns
5. **Validate**: Re-run on real rules
