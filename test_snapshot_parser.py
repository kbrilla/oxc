#!/usr/bin/env python3
"""
Test suite for snapshot parser.
Following TDD: Define tests FIRST, then implement to pass them.
"""

import unittest
import json
from parse_snapshot import parse_snapshot_file, clean_snapshot_code, SnapshotTestCase


class TestSnapshotParser(unittest.TestCase):
    """Test the snapshot parser with real-world examples."""

    def test_clean_snapshot_code_removes_line_numbers(self):
        """Test that line numbers (1 |, 2 |, etc.) are removed."""
        input_code = """    `␊
      1 | if (foo === 1) {}␊
      2 | else if (foo === 2) {}␊
    `"""

        expected = "if (foo === 1) {}\nelse if (foo === 2) {}"
        actual = clean_snapshot_code(input_code)

        self.assertEqual(actual, expected)

    def test_clean_snapshot_code_removes_special_chars(self):
        """Test that ␊ markers and backticks are removed."""
        input_code = "`␊foo␊bar␊`"

        expected = "foo\nbar"
        actual = clean_snapshot_code(input_code)

        self.assertEqual(actual, expected)

    def test_parse_simple_invalid_test(self):
        """Test parsing a simple invalid test case."""
        snapshot_content = """# Snapshot report for `test/prefer-switch.js`

## invalid(1): if (foo === 1) {} else if (foo === 2) {}
> Input

    `␊
      1 | if (foo === 1) {}␊
      2 | else if (foo === 2) {}␊
    `

> Output

    `␊
      1 | switch (foo) {␊
      2 | case 1: {}␊
      3 | }␊
    `
"""

        test_cases = parse_snapshot_file(snapshot_content)

        self.assertEqual(len(test_cases), 1)
        self.assertEqual(test_cases[0].test_number, 1)
        self.assertEqual(test_cases[0].test_type, "invalid")
        self.assertIn("if (foo === 1)", test_cases[0].input_code)
        self.assertIn("switch (foo)", test_cases[0].output_code)

    def test_parse_test_with_options(self):
        """Test parsing a test case with options."""
        snapshot_content = """## invalid(1): test with options
> Input

    `␊
      1 | if (foo === 1) {}␊
    `

> Options

    `␊
    [␊
      {␊
        "minimumCases": 2␊
      }␊
    ]␊
    `
"""

        test_cases = parse_snapshot_file(snapshot_content)

        self.assertEqual(len(test_cases), 1)
        self.assertIsNotNone(test_cases[0].options)
        self.assertIn("minimumCases", test_cases[0].options)
        self.assertIn("2", test_cases[0].options)

    def test_parse_test_without_output(self):
        """Test parsing a test case that has no output (error-only)."""
        snapshot_content = """## invalid(1): error only test
> Input

    `␊
      1 | while (bar) { if (foo === 1) { break; } }␊
    `

> Error 1/1

    `␊
    > 1 | while (bar) { if (foo === 1) { break; } }␊
    `
"""

        test_cases = parse_snapshot_file(snapshot_content)

        self.assertEqual(len(test_cases), 1)
        self.assertIsNone(test_cases[0].output_code)

    def test_parse_multiple_tests(self):
        """Test parsing multiple test cases from one file."""
        snapshot_content = """## invalid(1): test 1
> Input

    `␊
      1 | code1␊
    `

## invalid(2): test 2
> Input

    `␊
      1 | code2␊
    `

## invalid(3): test 3
> Input

    `␊
      1 | code3␊
    `
"""

        test_cases = parse_snapshot_file(snapshot_content)

        self.assertEqual(len(test_cases), 3)
        self.assertEqual(test_cases[0].test_number, 1)
        self.assertEqual(test_cases[1].test_number, 2)
        self.assertEqual(test_cases[2].test_number, 3)

    def test_parse_preserves_code_structure(self):
        """Test that multi-line code structure is preserved."""
        snapshot_content = """## invalid(1): multiline
> Input

    `␊
      1 | function foo() {␊
      2 |   if (a) {␊
      3 |     return true;␊
      4 |   }␊
      5 | }␊
    `
"""

        test_cases = parse_snapshot_file(snapshot_content)

        code = test_cases[0].input_code
        self.assertIn("function foo()", code)
        self.assertIn("if (a)", code)
        self.assertIn("return true", code)
        # Check that structure is preserved
        lines = code.split('\n')
        self.assertGreater(len(lines), 1)


class TestSnapshotCodegen(unittest.TestCase):
    """Test the Rust code generation from parsed snapshots."""

    def test_simple_invalid_case_to_rust(self):
        """Test generating Rust test from a simple invalid case."""
        test_case = SnapshotTestCase(
            test_number=1,
            test_type="invalid",
            code_summary="simple test",
            input_code="if (foo === 1) {}\nelse if (foo === 2) {}",
            options=None,
            output_code=None
        )

        # Expected Rust output (to be implemented)
        expected_pattern = r'#\[test\].*fn test_invalid_1'

        # TODO: Implement generate_rust_test(test_case)
        # For now, this test will fail - that's the TDD approach!
        # rust_code = generate_rust_test(test_case)
        # self.assertRegex(rust_code, expected_pattern)

    def test_case_with_options_to_rust(self):
        """Test generating Rust test with options."""
        test_case = SnapshotTestCase(
            test_number=1,
            test_type="invalid",
            code_summary="test with options",
            input_code="if (foo === 1) {}",
            options='[{"minimumCases": 2}]',
            output_code=None
        )

        # Expected: Rust code should include serde_json config
        # TODO: Implement and verify
        pass


if __name__ == "__main__":
    unittest.main()
