// Test snapshot parser on real prefer-switch data
use std::fs;

fn main() {
    // Read the snapshot file we downloaded
    let content =
        fs::read_to_string("snapshot_tests.json").expect("Failed to read snapshot_tests.json");

    println!("Successfully read {} bytes", content.len());

    // Try parsing with Rust parser
    println!("\nTesting Rust snapshot parser...");

    // Download prefer-switch snapshot
    let url = "https://raw.githubusercontent.com/sindresorhus/eslint-plugin-unicorn/refs/tags/v62.0.0/test/snapshots/prefer-switch.js.md";
    let snapshot_content = reqwest::blocking::get(url)
        .expect("Failed to download")
        .text()
        .expect("Failed to get text");

    println!("Downloaded {} bytes from {}", snapshot_content.len(), url);

    // Parse it
    let test_cases = rulegen::snapshot::parse_snapshot_file(&snapshot_content);

    println!("\n✅ Parsed {} test cases!", test_cases.len());

    // Show first few
    for (i, test) in test_cases.iter().take(5).enumerate() {
        println!("\nTest {}: {:?}", i + 1, test.test_type);
        println!("  Input length: {}", test.input_code.len());
        println!("  Has options: {}", test.options.is_some());
        println!("  Has output: {}", test.output_code.is_some());
    }

    // Find the 50-case test (test 11 based on Python output)
    if let Some(test_11) = test_cases.get(10) {
        // 0-indexed
        println!("\n🎯 Test 11 (the 50-case test):");
        println!("  Input lines: {}", test_11.input_code.lines().count());
        println!(
            "  First 100 chars: {}",
            &test_11.input_code.chars().take(100).collect::<String>()
        );
    }
}
