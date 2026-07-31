use cortex_pipeline::context::{
    CognifiedEntity, EntityMetrics, ExtractedEntity, PipelineContext, PipelineInput,
};
use cortex_pipeline::stage::{CognifyStage, EmbedStage, ExtractStage, LoadStage, Stage};
use std::collections::HashMap;
use std::fs;
use tempfile::tempdir;

#[tokio::test]
async fn test_pipeline_context_unicode_and_binary_boundaries() {
    let unicode_path = "src/🦀/🎉_test_ünicöde.rs".to_string();
    let unicode_content = "fn 𝔽𝕦𝕟𝕔𝕥𝕚𝕠𝕟() { let x = \"Ancient text: ⲁⲃⲅⲇ 𐌀𐌁𐌂𐌄\"; }".to_string();

    let mut context = PipelineContext::from_content(
        unicode_path.clone(),
        unicode_content.clone(),
        Some("rs".to_string()),
    );

    if let PipelineInput::Content { path, content, .. } = &context.input {
        assert_eq!(path, &unicode_path);
        assert_eq!(content, &unicode_content);
    } else {
        panic!("Expected PipelineInput::Content");
    }
    assert!(!context.complete);

    let mut meta = HashMap::new();
    meta.insert("lang".to_string(), serde_json::json!("rust"));
    meta.insert("sym".to_string(), serde_json::json!("𝔽𝕦𝕟𝕔𝕥𝕚𝕠𝕟"));

    let entity = ExtractedEntity {
        id: "func:𝔽𝕦𝕟𝕔𝕥𝕚𝕠𝕟".to_string(),
        entity_type: "function".to_string(),
        name: "𝔽𝕦𝕟𝕔𝕥𝕚𝕠𝕟".to_string(),
        path: unicode_path,
        line: Some(1),
        source: Some("fn 𝔽𝕦𝕟𝕔𝕥𝕚𝕠𝕟() {}".to_string()),
        docstring: Some("Unicode function test".to_string()),
        metadata: meta,
    };

    context.extracted.push(entity);
    assert_eq!(context.extracted.len(), 1);
}

#[tokio::test]
async fn test_extract_stage_adversarial_limits() {
    let tmp = tempdir().unwrap();
    let large_file_path = tmp.path().join("large_file.rs");
    fs::write(&large_file_path, "fn main() { println!(\"This exceeds 5 bytes limit\"); }").unwrap();

    let extract = ExtractStage::new()
        .with_max_file_size(5) // tiny limit: 5 bytes
        .with_max_files(1);

    let mut context = PipelineContext::from_file(large_file_path);

    let res = extract.process(&mut context).await;
    assert!(res.is_ok(), "Process should handle oversized file gracefully");
    let result = res.unwrap();
    assert_eq!(result.processed_count, 0, "Oversized file should be skipped");
    assert_eq!(result.skipped_count, 1);
    assert!(!result.warnings.is_empty());
}

#[tokio::test]
async fn test_pipeline_full_ecl_flow_adversarial() {
    let extract = ExtractStage::new().with_max_file_size(1000000);
    let cognify = CognifyStage::new().with_summarization(true);
    let embed = EmbedStage::new().with_dimension(64);
    let load = LoadStage::new().with_batch_size(100);

    let mut context = PipelineContext::from_content(
        "complex.py".to_string(),
        "def process_data(x):\n    return x * 2\n".to_string(),
        Some("py".to_string()),
    );

    extract.process(&mut context).await.unwrap();
    cognify.process(&mut context).await.unwrap();
    let emb_res = embed.process(&mut context).await.unwrap();
    assert!(emb_res.warnings.iter().any(|w| w.contains("stub")));

    let load_res = load.process(&mut context).await.unwrap();
    assert!(load_res.warnings.iter().any(|w| w.contains("stub")));
    assert!(context.complete);
}

#[tokio::test]
async fn test_cognified_entity_builder_resilience() {
    let entity = CognifiedEntity {
        extracted: ExtractedEntity {
            id: "class:Empty".to_string(),
            entity_type: "class".to_string(),
            name: "Empty".to_string(),
            path: "".to_string(),
            line: None,
            source: None,
            docstring: None,
            metadata: HashMap::new(),
        },
        relationships: Vec::new(),
        metrics: EntityMetrics {
            cyclomatic_complexity: 1,
            lines_of_code: 10,
            parameter_count: 0,
            nesting_depth: 1,
        },
        importance: 0.85,
        summary: Some("Empty class summary".to_string()),
    };

    assert_eq!(entity.extracted.name, "Empty");
    assert_eq!(entity.summary.unwrap(), "Empty class summary");
    assert_eq!(entity.importance, 0.85);
}
