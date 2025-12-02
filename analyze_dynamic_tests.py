#!/usr/bin/env python3
"""
Analyze which upstream test files use dynamic JavaScript patterns.

This script downloads upstream test files and identifies patterns that require
JS execution during codegen:
- Template literals with expressions: `foo ${bar} baz`
- Array methods: .map(), .flatMap(), .reduce(), etc.
- Spread operators: [...array]
- Ternary expressions
- String concatenation
- External variable references

Usage:
    python3 analyze_dynamic_tests.py
"""

import json
import re
import sys
from pathlib import Path
from typing import Dict, List, Set
import urllib.request
import urllib.error

# Plugin configurations from rulegen/src/main.rs
PLUGINS = {
    "eslint": {
        "test_url": "https://raw.githubusercontent.com/eslint/eslint/main/tests/lib/rules",
        "pattern": "*.js"
    },
    "jest": {
        "test_url": "https://raw.githubusercontent.com/jest-community/eslint-plugin-jest/main/src/rules/__tests__",
        "pattern": "*.test.js"
    },
    "typescript-eslint": {
        "test_url": "https://raw.githubusercontent.com/typescript-eslint/typescript-eslint/main/packages/eslint-plugin/tests/rules",
        "pattern": "*.test.ts"
    },
    "unicorn": {
        "test_url": "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/main/test",
        "pattern": "*.mjs"
    },
    "import": {
        "test_url": "https://raw.githubusercontent.com/import-js/eslint-plugin-import/main/tests/src/rules",
        "pattern": "*.js"
    },
    "react": {
        "test_url": "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-react/master/tests/lib/rules",
        "pattern": "*.js"
    },
    "jsx-a11y": {
        "test_url": "https://raw.githubusercontent.com/jsx-eslint/eslint-plugin-jsx-a11y/main/__tests__/src/rules",
        "pattern": "*.js"
    },
    "nextjs": {
        "test_url": "https://raw.githubusercontent.com/vercel/next.js/canary/test/unit/eslint-plugin-next",
        "pattern": "*.test.js"
    },
    "jsdoc": {
        "test_url": "https://raw.githubusercontent.com/gajus/eslint-plugin-jsdoc/main/test/rules/assertions",
        "pattern": "*.js"
    },
    "n": {
        "test_url": "https://raw.githubusercontent.com/eslint-community/eslint-plugin-n/master/tests/lib/rules",
        "pattern": "*.js"
    },
    "promise": {
        "test_url": "https://raw.githubusercontent.com/eslint-community/eslint-plugin-promise/main/__tests__",
        "pattern": "*.js"
    },
    "vitest": {
        "test_url": "https://raw.githubusercontent.com/veritem/eslint-plugin-vitest/main/tests",
        "pattern": "*.test.ts"
    },
    "regexp": {
        "test_url": "https://raw.githubusercontent.com/ota-meshi/eslint-plugin-regexp/master/tests/lib/rules",
        "pattern": "*.ts"
    },
    "vue": {
        "test_url": "https://raw.githubusercontent.com/vuejs/eslint-plugin-vue/master/tests/lib/rules",
        "pattern": "*.js"
    },
}

# Patterns that indicate dynamic JS
DYNAMIC_PATTERNS = {
    "template_literal": r"`[^`]*\$\{[^}]+\}[^`]*`",
    "array_map": r"\.map\s*\(",
    "array_flatMap": r"\.flatMap\s*\(",
    "array_reduce": r"\.reduce\s*\(",
    "array_filter": r"\.filter\s*\(",
    "spread": r"\.\.\.",
    "string_concat": r"\+\s*['\"`]",
    "ternary": r"\?\s*.+\s*:",
}


def analyze_test_file(content: str, filename: str) -> Dict[str, List[str]]:
    """Analyze a single test file for dynamic patterns."""
    findings = {}

    for pattern_name, pattern in DYNAMIC_PATTERNS.items():
        matches = re.findall(pattern, content)
        if matches:
            findings[pattern_name] = matches[:5]  # Limit to first 5 examples

    return findings


def main():
    print("Analyzing dynamic JS usage across all plugins...")
    print(f"Checking {len(PLUGINS)} plugins\n")

    results = {}

    for plugin_name, config in PLUGINS.items():
        print(f"Analyzing {plugin_name}...")
        # Note: This is a placeholder - actual implementation would need to:
        # 1. List files in the directory
        # 2. Download each test file
        # 3. Analyze content
        # For now, just note that we need this data
        results[plugin_name] = {
            "test_url": config["test_url"],
            "status": "TODO: Implement file listing and analysis"
        }

    # Save results
    output_file = Path("dynamic_test_analysis.json")
    with open(output_file, "w") as f:
        json.dump(results, f, indent=2)

    print(f"\nResults saved to: {output_file}")
    print("\nNext steps:")
    print("1. Implement GitHub API calls to list test files")
    print("2. Download and analyze each file")
    print("3. Generate report of which rules use dynamic JS")


if __name__ == "__main__":
    main()
