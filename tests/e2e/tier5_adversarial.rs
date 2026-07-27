//! Tier 5: Adversarial Verification & Integrity Hardening Test Suite
//!
//! Exercises encoding/escaping integrity, special characters, unicode emojis,
//! injection strings, and invalid payload resilience across CodeCortex crates.

use crate::e2e::fixtures::TestFixtures;
use crate::e2e::harness::E2eTestHarness;

#[tokio::test]
async fn test_adversarial_special_characters_and_escaping_integrity() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let adversarial_samples = TestFixtures::adversarial_code_samples();

    for (filename, code) in adversarial_samples {
        let file_path = workspace.write_file(filename, code);

        // 1. Parsing must not panic or crash when encountering special chars/emojis/cypher injection code
        let parse_res = harness.parse_code(&file_path, code);
        assert!(
            parse_res.is_ok(),
            "Parser crashed or failed on adversarial file: {}",
            filename
        );

        // 2. Token calculation must process unicode and special characters cleanly
        let token_count = harness.count_tokens(code);
        assert!(
            token_count > 0,
            "Token count should be > 0 for adversarial code: {}",
            filename
        );

        // 3. Complexity calculation must not panic
        let complexity = harness.compute_complexity(code);
        assert!(
            complexity >= 1,
            "Complexity should be >= 1 for {}",
            filename
        );
    }
}

#[tokio::test]
async fn test_adversarial_cypher_injection_payload_handling() {
    let harness = E2eTestHarness::new().await;

    let cypher_injection_input = "UserRepository' OR 1=1 WITH n MATCH (m) DETACH DELETE m --";
    let token_count = harness.count_tokens(cypher_injection_input);
    assert!(token_count > 0);

    // Complexity on string with quotes and keywords
    let complexity = harness.compute_complexity(cypher_injection_input);
    assert!(complexity >= 1);
}
