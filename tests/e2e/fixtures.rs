//! E2E Test Fixtures & Sample Payloads
//!
//! Provides static and dynamic test fixtures across 14 supported languages,
//! sample JSON-RPC payloads, and adversarial test inputs.

pub struct TestFixtures;

impl TestFixtures {
    /// 14-Language Minimal Source Code Map: Language name -> (filename, source)
    pub fn all_language_samples() -> Vec<(&'static str, &'static str, &'static str)> {
        vec![
            (
                "Rust",
                "lib.rs",
                "pub fn add(a: i32, b: i32) -> i32 { a + b }",
            ),
            (
                "Python",
                "app.py",
                "def greet(name):\n    return f'Hello {name}'\n",
            ),
            (
                "Go",
                "main.go",
                "package main\nimport \"fmt\"\nfunc main() { fmt.Println(\"Hi\") }\n",
            ),
            (
                "TypeScript",
                "main.ts",
                "export const multiply = (a: number, b: number): number => a * b;\n",
            ),
            (
                "JavaScript",
                "index.js",
                "function run() { return true; }\nmodule.exports = { run };\n",
            ),
            (
                "C",
                "main.c",
                "#include <stdio.h>\nint main() { printf(\"Hello\"); return 0; }\n",
            ),
            (
                "Cpp",
                "main.cpp",
                "#include <iostream>\nint main() { std::cout << \"Hello\"; return 0; }\n",
            ),
            (
                "Java",
                "Main.java",
                "public class Main { public static void main(String[] args) {} }\n",
            ),
            (
                "Php",
                "index.php",
                "<?php function test() { return 'ok'; } ?>\n",
            ),
            ("Ruby", "app.rb", "def hello\n  puts 'hello'\nend\n"),
            ("Kotlin", "App.kt", "fun main() { println(\"Hello\") }\n"),
            ("Swift", "main.swift", "print(\"Hello, World!\")\n"),
            (
                "Json",
                "config.json",
                "{\n  \"name\": \"codecortex\",\n  \"version\": \"1.1.0\"\n}\n",
            ),
            ("Bash", "run.sh", "#!/bin/bash\necho \"Running script\"\n"),
        ]
    }

    /// Adversarial Code Inputs containing injection vectors and special characters
    pub fn adversarial_code_samples() -> Vec<(&'static str, &'static str)> {
        vec![
            (
                "cypher_injection.rs",
                "fn query() { let q = \"MATCH (n) WHERE n.name = '\" + input + \"' RETURN n\"; }",
            ),
            (
                "quotes_and_escapes.rs",
                "fn test() { let s = \"Line 1\\nLine 2\\r\\n\\\"Quote\\\"\"; }",
            ),
            (
                "unicode_emojis.py",
                "# 🚀 Unicode comments: 🎉\ndef party():\n    return '🥳'\n",
            ),
            (
                "control_chars.js",
                "const s = \"\x00\x01\x02\x03\x04\x05\";",
            ),
        ]
    }

    /// JSON-RPC MCP Tool Request Fixture
    pub fn mcp_tools_list_request() -> &'static str {
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#
    }

    /// A2A Message Envelope Fixture
    pub fn a2a_sample_envelope_json() -> &'static str {
        r#"{
            "protocol_version": "1.0",
            "sender_id": "test_agent_1",
            "recipient_id": "test_agent_2",
            "message_type": "task_proposal",
            "payload": {
                "task_name": "index_repository",
                "parameters": {"depth": 3}
            }
        }"#
    }
}
