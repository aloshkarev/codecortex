use cortex_pipeline::context::PipelineContext;
use cortex_pipeline::stage::{CognifyStage, EmbedStage, ExtractStage, LoadStage, Stage};

#[tokio::test]
async fn test_pipeline_stubs_warnings_and_bounds() {
    let extract = ExtractStage::new().with_max_file_size(10).with_max_files(0);
    let cognify = CognifyStage::new().with_summarization(true);
    let embed = EmbedStage::new().with_dimension(128);
    let load = LoadStage::new().with_batch_size(10);

    let mut context = PipelineContext::from_content(
        "main.rs".to_string(),
        "fn main() { println!(\"hello\"); }".to_string(),
        Some("rs".to_string()),
    );

    let res_ext = extract.process(&mut context).await.unwrap();
    assert_eq!(res_ext.processed_count, 1);

    let res_cog = cognify.process(&mut context).await.unwrap();
    assert_eq!(res_cog.processed_count, 1);

    let res_emb = embed.process(&mut context).await.unwrap();
    assert_eq!(res_emb.processed_count, 1);
    assert!(!res_emb.warnings.is_empty());
    assert!(res_emb.warnings[0].contains("stub"));

    let res_load = load.process(&mut context).await.unwrap();
    assert_eq!(res_load.processed_count, 1);
    assert!(!res_load.warnings.is_empty());
    assert!(res_load.warnings[0].contains("stub"));
    assert!(context.complete);
}

#[tokio::test]
async fn test_embed_stage_zero_dimension_fails() {
    let extract = ExtractStage::new();
    let embed = EmbedStage::new().with_dimension(0);
    let cognify = CognifyStage::new();
    let mut context = PipelineContext::from_content(
        "main.rs".to_string(),
        "fn main() {}".to_string(),
        Some("rs".to_string()),
    );
    extract.process(&mut context).await.unwrap();
    cognify.process(&mut context).await.unwrap();

    let res = embed.process(&mut context).await;
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("greater than zero"));
}
