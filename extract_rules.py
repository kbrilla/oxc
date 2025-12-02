#!/usr/bin/env python3
"""
Extract all rule names from oxc GitHub tracking issues.
Outputs organized lists by plugin for the comprehensive analysis.
"""

import re
import json
from collections import defaultdict

# Define all tracking issues with their plugin names
TRACKING_ISSUES = {
    "479": "eslint",
    "2180": "typescript-eslint",
    "1117": "import",
    "1170": "jsdoc",
    "493": "n",
    "1141": "jsx-a11y",
    "492": "jest",
    "684": "unicorn",
    "1022": "react",
    "4655": "react-perf",
    "4656": "nextjs",
    "11440": "vitest",
    "11439": "promise",
    "1929": "security",
    "2041": "tree-shaking",
    "2174": "oxc"
}

def extract_rule_name_from_url(url):
    """Extract rule name from ESLint plugin URL"""
    patterns = [
        r'/rules/([a-z0-9-]+)(?:\)|$)',  # Most common pattern
        r'@([a-z0-9-]+/[a-z0-9-]+)(?:\)|$)',  # Scoped packages
    ]
    
    for pattern in patterns:
        match = re.search(pattern, url)
        if match:
            return match.group(1)
    return None

# Manually extracted from the issues (to be populated)
# Format: {"plugin_name": [list of rule names]}
rules_by_plugin = defaultdict(list)

print(json.dumps(dict(rules_by_plugin), indent=2))
