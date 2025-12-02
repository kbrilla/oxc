#!/usr/bin/env python3
"""
Parse unicorn snapshot files (.md format) and extract test cases.

Example snapshot format:
## invalid(1): if (foo === 1) {} else if (foo === 2) {}
> Input

    `␊
      1 | if (foo === 1) {}␊
      2 | else if (foo === 2) {}␊
    `

> Options

    `␊
    [␊
      {␊
        "minimumCases": 2␊
      }␊
    ]␊
    `

> Output

    `␊
Test case structure:
- Header: ## invalid(N): <code summary>
- Input: Actual code to lint
- Options: Optional JSON configuration
- Output: Expected fixed code (for fixers)
- Error: Expected error messages

Usage:
    python3 parse_snapshot.py <snapshot_url>
"""

import re
import json
import sys
from dataclasses import dataclass
from typing import Optional, List
import urllib.request

@dataclass
class SnapshotTestCase:
    """Represents a single test case from a snapshot file."""
    test_number: int
    test_type: str  # "invalid" or "valid"
    code_summary: str
    input_code: str
    options: Optional[str] = None  # JSON string
    output_code: Optional[str] = None
    errors: Optional[List[str]] = None


def clean_snapshot_code(code: str) -> str:
    """
    Clean snapshot code block by removing line numbers and special characters.

    Example input:
        `␊
          1 | if (foo === 1) {}␊
          2 | else if (foo === 2) {}␊
        `

   Output:
        if (foo === 1) {}
        else if (foo === 2) {}
    """
    # Remove leading/trailing backticks first
    code = code.strip()
    if code.startswith('`'):
        code = code[1:]
    if code.endswith('`'):
        code = code[:-1]

    # Replace ␊ with actual newlines BEFORE processing lines
    code = code.replace('␊', '\n')

    # Remove line numbers (format: "  1 | code")
    lines = []
    for line in code.split('\n'):
        # Match "  123 | code" pattern
        match = re.match(r'^\s*\d+\s*\|\s*(.*)$', line)
        if match:
            lines.append(match.group(1))
        elif line.strip():  # Keep non-empty lines without numbers
            lines.append(line.strip())

    return '\n'.join(lines)


def parse_snapshot_file(content: str) -> List[SnapshotTestCase]:
    """Parse a snapshot .md file and extract all test cases."""
    test_cases = []

    # Split by test case headers (## invalid(N): or ## valid(N):)
    test_pattern = r'## (invalid|valid)\((\d+)\): (.+?)(?=\n>|\n##|$)'

    for match in re.finditer(test_pattern, content, re.DOTALL):
        test_type = match.group(1)
        test_number = int(match.group(2))
        code_summary = match.group(3).strip()

        # Find the sections following this header
        start_pos = match.end()
       # Find next header or end of file
        next_match = re.search(r'\n## ', content[start_pos:])
        end_pos = start_pos + next_match.start() if next_match else len(content)
        section_content = content[start_pos:end_pos]

        # Extract Input
        input_match = re.search(r'> Input\n+(.+?)(?=\n>|\n##|$)', section_content, re.DOTALL)
        input_code = clean_snapshot_code(input_match.group(1)) if input_match else ""

        # Extract Options (optional)
        options_match = re.search(r'> Options\n+(.+?)(?=\n>|\n##|$)', section_content, re.DOTALL)
        options = clean_snapshot_code(options_match.group(1)) if options_match else None

        # Extract Output (for fixers)
        output_match = re.search(r'> Output\n+(.+?)(?=\n>|\n##|$)', section_content, re.DOTALL)
        output_code = clean_snapshot_code(output_match.group(1)) if output_match else None

        test_cases.append(SnapshotTestCase(
            test_number=test_number,
            test_type=test_type,
            code_summary=code_summary,
            input_code=input_code,
            options=options,
            output_code=output_code
        ))

    return test_cases


def main():
    if len(sys.argv) < 2:
        print("Usage: python3 parse_snapshot.py <snapshot_url>")
        sys.exit(1)

    url = sys.argv[1]
    print(f"Fetching snapshot from: {url}")

    with urllib.request.urlopen(url) as response:
        content = response.read().decode('utf-8')

    test_cases = parse_snapshot_file(content)

    print(f"\nParsed {len(test_cases)} test cases:\n")

    for tc in test_cases[:5]:  # Show first 5
        print(f"Test {tc.test_number} ({tc.test_type}):")
        print(f"  Summary: {tc.code_summary[:60]}...")
        print(f"  Input: {tc.input_code[:60]}...")
        if tc.options:
            print(f"  Options: {tc.options[:60]}...")
        print()

    # Save as JSON
    output_file = "snapshot_tests.json"
    with open(output_file, "w") as f:
        json.dump([
            {
                "test_number": tc.test_number,
                "test_type": tc.test_type,
                "code_summary": tc.code_summary,
                "input_code": tc.input_code,
                "options": tc.options,
                "output_code": tc.output_code
            }
            for tc in test_cases
        ], f, indent=2)

    print(f"Saved {len(test_cases)} test cases to {output_file}")


if __name__ == "__main__":
    main()
