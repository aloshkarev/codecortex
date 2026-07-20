//! Hybrid ranking over vector search results
//!
//! This module provides [`HybridSearch`]: semantic vector retrieval plus
//! **in-crate** re-ranking (RRF fusion, intent/kind priors, freshness/token
//! penalties). It does **not** open a FalkorDB / graph client — structural
//! enrichment belongs in MCP/CLI layers that already hold a `GraphClient`.
//!
//! ## Search Types
//!
//! - **Semantic**: Pure vector similarity search
//! - **Structural**: Same retrieval path as hybrid today (metadata priors only;
//!   no graph traversal in this crate)
//! - **Hybrid**: Vector search re-ranked with lexical/intent/freshness signals

use crate::{Embedder, MetadataValue, SearchResult, VectorStore};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// Search type for hybrid queries
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SearchType {
    /// Pure vector similarity search
    #[default]
    Semantic,
    /// Graph traversal queries
    Structural,
    /// Vector search enriched with graph context
    Hybrid,
}

impl std::fmt::Display for SearchType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Semantic => write!(f, "semantic"),
            Self::Structural => write!(f, "structural"),
            Self::Hybrid => write!(f, "hybrid"),
        }
    }
}

impl std::str::FromStr for SearchType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "semantic" | "vector" => Ok(Self::Semantic),
            "structural" | "graph" => Ok(Self::Structural),
            "hybrid" | "combined" => Ok(Self::Hybrid),
            _ => Err(format!("Unknown search type: {}", s)),
        }
    }
}

/// Result from hybrid search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridResult {
    /// Search result from vector store
    pub result: SearchResult,
    /// Optional graph enrichment filled by higher layers (always `None` inside this crate)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graph_context: Option<GraphContext>,
    /// Combined relevance score
    pub combined_score: f32,
}

/// Optional graph context for a search result.
///
/// Reserved for callers that join vector hits with FalkorDB; `HybridSearch` in
/// this crate never populates these fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphContext {
    /// Number of callers
    pub callers_count: usize,
    /// Number of callees
    pub callees_count: usize,
    /// Related symbols (same file, class, etc.)
    pub related_symbols: Vec<String>,
    /// Centrality score in the graph
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centrality: Option<f32>,
}

/// Hybrid search: vector retrieval + metadata-aware re-ranking
pub struct HybridSearch {
    vector_store: Arc<dyn VectorStore>,
    embedder: Arc<dyn Embedder>,
    use_rrf_fusion: bool,
}

#[derive(Debug, Clone, Copy)]
enum QueryIntent {
    Bugfix,
    Refactor,
    Tests,
    ApiUsage,
    Explore,
}

impl HybridSearch {
    /// Create a new hybrid search instance (RRF fusion enabled by default).
    pub fn new(vector_store: Arc<dyn VectorStore>, embedder: Arc<dyn Embedder>) -> Self {
        Self::with_fusion(vector_store, embedder, true)
    }

    /// Create hybrid search with explicit fusion mode (`true` = RRF, `false` = legacy weighted sum).
    pub fn with_fusion(
        vector_store: Arc<dyn VectorStore>,
        embedder: Arc<dyn Embedder>,
        use_rrf_fusion: bool,
    ) -> Self {
        Self {
            vector_store,
            embedder,
            use_rrf_fusion,
        }
    }

    /// Search for code using the specified search type
    pub async fn search(
        &self,
        query: &str,
        search_type: SearchType,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        match search_type {
            SearchType::Semantic => self.semantic_search(query, k).await,
            // Structural: no graph client here — same re-ranker as hybrid (metadata priors).
            SearchType::Structural => self.hybrid_search(query, k).await,
            SearchType::Hybrid => self.hybrid_search(query, k).await,
        }
    }

    /// Pure semantic (vector) search
    pub async fn semantic_search(
        &self,
        query: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let embedding = self.embedder.embed_query(query).await?;

        let results = self.vector_store.search(embedding, k).await?;

        Ok(results
            .into_iter()
            .map(|r| HybridResult {
                combined_score: r.score,
                graph_context: None,
                result: r,
            })
            .collect())
    }

    /// Semantic search with metadata filter
    pub async fn semantic_search_with_filter(
        &self,
        query: &str,
        k: usize,
        filter: HashMap<String, MetadataValue>,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let embedding = self.embedder.embed_query(query).await?;

        let results = self
            .vector_store
            .search_with_filter(embedding, k, filter)
            .await?;

        Ok(results
            .into_iter()
            .map(|r| HybridResult {
                combined_score: r.score,
                graph_context: None,
                result: r,
            })
            .collect())
    }

    /// Hybrid search with lexical/intent/freshness re-ranking (no graph I/O)
    pub async fn hybrid_search(
        &self,
        query: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let intent = detect_intent(query);
        let semantic_results = self.semantic_search(query, k * 3).await?;
        let mut reranked: Vec<HybridResult> = semantic_results
            .into_iter()
            .map(|mut r| {
                let vector_score = r.result.score;
                let graph_score = estimated_graph_signal(&r);
                let lexical_hint = lexical_metadata_hint(query, &r);
                let intent_boost = intent_kind_boost(intent, &r);
                let generation_boost = generation_context_boost(intent, &r);
                let freshness_penalty = freshness_penalty(&r);
                let token_penalty = token_cost_penalty(&r);
                let generated_penalty = generated_or_vendor_penalty(&r);
                let (w_vector, w_graph, w_lexical) = intent_weights(intent);
                r.combined_score = (vector_score * w_vector)
                    + (graph_score * w_graph)
                    + (lexical_hint * w_lexical)
                    + intent_boost
                    + generation_boost
                    - freshness_penalty
                    - token_penalty
                    - generated_penalty;
                r
            })
            .collect();

        reranked.sort_by(|a, b| {
            b.combined_score
                .partial_cmp(&a.combined_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        if self.use_rrf_fusion {
            let vector_ranked: Vec<String> = reranked.iter().map(|r| r.result.id.clone()).collect();
            let mut lexical_ranked: Vec<(String, f32)> = reranked
                .iter()
                .map(|r| {
                    let hint = lexical_metadata_hint(query, r);
                    (r.result.id.clone(), hint)
                })
                .collect();
            lexical_ranked
                .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            let lexical_ids: Vec<String> = lexical_ranked.into_iter().map(|(id, _)| id).collect();
            let fused = rrf_fuse_ids(&[vector_ranked, lexical_ids], 60.0);
            let score_map: HashMap<String, f32> =
                fused.into_iter().map(|(id, s)| (id, s as f32)).collect();
            for item in &mut reranked {
                if let Some(s) = score_map.get(&item.result.id) {
                    item.combined_score = *s;
                }
                apply_ranking_penalties(item);
            }
            reranked.sort_by(|a, b| {
                b.combined_score
                    .partial_cmp(&a.combined_score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }

        reranked.truncate(k);
        Ok(reranked)
    }

    /// Search within a specific repository
    pub async fn search_in_repository(
        &self,
        query: &str,
        repository: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let mut filter = HashMap::new();
        filter.insert(
            "repository".to_string(),
            MetadataValue::String(repository.to_string()),
        );

        self.semantic_search_with_filter(query, k, filter).await
    }

    /// Search across all repositories or a filtered subset.
    pub async fn search_across_repositories(
        &self,
        query: &str,
        repositories: Option<&[String]>,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let embedding = self.embedder.embed_query(query).await?;

        let results = match repositories {
            Some(repos) if repos.len() == 1 => {
                let mut filter = HashMap::new();
                filter.insert(
                    "repository".to_string(),
                    MetadataValue::String(repos[0].clone()),
                );
                self.vector_store
                    .search_with_filter(embedding, k * 3, filter)
                    .await?
            }
            Some(repos) => {
                let all_results = self
                    .vector_store
                    .search(embedding, k * 3 * repos.len())
                    .await?;
                all_results
                    .into_iter()
                    .filter(|r| {
                        r.metadata
                            .get("repository")
                            .and_then(|v| match v {
                                MetadataValue::String(s) => Some(s.as_str()),
                                _ => None,
                            })
                            .is_some_and(|repo| repos.iter().any(|r| r == repo))
                    })
                    .collect()
            }
            None => self.vector_store.search(embedding, k * 3).await?,
        };

        let mut hybrid_results: Vec<HybridResult> = results
            .into_iter()
            .map(|r| HybridResult {
                combined_score: r.score,
                result: r,
                graph_context: None,
            })
            .collect();

        hybrid_results.sort_by(|a, b| {
            b.combined_score
                .partial_cmp(&a.combined_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        hybrid_results.truncate(k);
        Ok(hybrid_results)
    }

    /// Find similar code across projects excluding the source repository.
    pub async fn find_similar_across_projects(
        &self,
        query: &str,
        source_repo: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let embedding = self.embedder.embed_query(query).await?;
        let all_results = self.vector_store.search(embedding, k * 5).await?;

        let mut cross_project: Vec<HybridResult> = all_results
            .into_iter()
            .filter(|r| {
                r.metadata
                    .get("repository")
                    .and_then(|v| match v {
                        MetadataValue::String(s) => Some(s.as_str()),
                        _ => None,
                    })
                    .is_none_or(|repo| repo != source_repo)
            })
            .map(|r| HybridResult {
                combined_score: r.score,
                result: r,
                graph_context: None,
            })
            .collect();

        cross_project.sort_by(|a, b| {
            b.combined_score
                .partial_cmp(&a.combined_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        cross_project.truncate(k);
        Ok(cross_project)
    }

    /// Search in a specific repository and branch.
    pub async fn search_in_repository_and_branch(
        &self,
        query: &str,
        repository: &str,
        branch: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let embedding = self.embedder.embed_query(query).await?;
        let mut filter = HashMap::new();
        filter.insert(
            "repository".to_string(),
            MetadataValue::String(repository.to_string()),
        );
        filter.insert(
            "branch".to_string(),
            MetadataValue::String(branch.to_string()),
        );

        let results = self
            .vector_store
            .search_with_filter(embedding, k, filter)
            .await?;
        Ok(results
            .into_iter()
            .map(|r| HybridResult {
                combined_score: r.score,
                result: r,
                graph_context: None,
            })
            .collect())
    }

    /// Search within a specific file
    pub async fn search_in_file(
        &self,
        query: &str,
        path: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let mut filter = HashMap::new();
        filter.insert("path".to_string(), MetadataValue::String(path.to_string()));

        self.semantic_search_with_filter(query, k, filter).await
    }

    /// Search for symbols by kind (function, class, etc.)
    pub async fn search_by_kind(
        &self,
        query: &str,
        kind: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let mut filter = HashMap::new();
        filter.insert("kind".to_string(), MetadataValue::String(kind.to_string()));

        self.semantic_search_with_filter(query, k, filter).await
    }

    /// Search for symbols in a specific language
    pub async fn search_by_language(
        &self,
        query: &str,
        language: &str,
        k: usize,
    ) -> Result<Vec<HybridResult>, crate::VectorError> {
        let mut filter = HashMap::new();
        filter.insert(
            "language".to_string(),
            MetadataValue::String(language.to_string()),
        );

        self.semantic_search_with_filter(query, k, filter).await
    }

    /// Index a code document
    pub async fn index_document(
        &self,
        id: &str,
        content: &str,
        metadata: HashMap<String, MetadataValue>,
    ) -> Result<(), crate::VectorError> {
        let embedding = self.embedder.embed_document(content).await?;
        self.vector_store.upsert(id, embedding, metadata).await
    }

    /// Index multiple documents
    pub async fn index_documents(
        &self,
        documents: Vec<crate::schema::VectorDocument>,
    ) -> Result<usize, crate::VectorError> {
        if documents.is_empty() {
            return self.vector_store.upsert_batch(Vec::new()).await;
        }

        // Generate embeddings for all documents
        let texts: Vec<&str> = documents.iter().map(|d| d.content.as_str()).collect();
        let embeddings = self.embedder.embed_documents(&texts).await?;

        if embeddings.len() != documents.len() {
            return Err(crate::VectorError::EmbeddingError(
                crate::EmbeddingError::InvalidResponse(format!(
                    "embedder returned {} embeddings for {} documents",
                    embeddings.len(),
                    documents.len()
                )),
            ));
        }

        // Attach embeddings to documents
        let mut documents_with_embeddings = Vec::new();
        for (mut doc, embedding) in documents.into_iter().zip(embeddings) {
            doc.embedding = embedding;
            documents_with_embeddings.push(doc);
        }

        self.vector_store
            .upsert_batch(documents_with_embeddings)
            .await
    }

    /// Get the underlying vector store
    pub fn vector_store(&self) -> &dyn VectorStore {
        self.vector_store.as_ref()
    }

    /// Get the underlying embedder
    pub fn embedder(&self) -> &dyn Embedder {
        self.embedder.as_ref()
    }
}

fn detect_intent(query: &str) -> QueryIntent {
    let q = query.to_ascii_lowercase();
    if q.contains("bug") || q.contains("error") || q.contains("panic") || q.contains("fix") {
        QueryIntent::Bugfix
    } else if q.contains("refactor") || q.contains("cleanup") || q.contains("rename") {
        QueryIntent::Refactor
    } else if q.contains("test") || q.contains("assert") || q.contains("spec") {
        QueryIntent::Tests
    } else if q.contains("how to") || q.contains("usage") || q.contains("example") {
        QueryIntent::ApiUsage
    } else {
        QueryIntent::Explore
    }
}

fn intent_weights(intent: QueryIntent) -> (f32, f32, f32) {
    match intent {
        QueryIntent::Bugfix => (0.60, 0.25, 0.15),
        QueryIntent::Refactor => (0.50, 0.35, 0.15),
        QueryIntent::Tests => (0.45, 0.20, 0.35),
        QueryIntent::ApiUsage => (0.55, 0.20, 0.25),
        QueryIntent::Explore => (0.65, 0.15, 0.20),
    }
}

fn estimated_graph_signal(result: &HybridResult) -> f32 {
    result
        .graph_context
        .as_ref()
        .map(|ctx| ((ctx.callers_count + ctx.callees_count) as f32 / 16.0).min(1.0))
        .unwrap_or(0.0)
}

fn rrf_fuse_ids(rank_lists: &[Vec<String>], k: f64) -> Vec<(String, f64)> {
    let mut scores: HashMap<String, f64> = HashMap::new();
    for list in rank_lists {
        for (rank, id) in list.iter().enumerate() {
            let contribution = 1.0 / (k + (rank as f64) + 1.0);
            *scores.entry(id.clone()).or_insert(0.0) += contribution;
        }
    }
    let mut fused: Vec<(String, f64)> = scores.into_iter().collect();
    fused.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    fused
}

fn lexical_metadata_hint(query: &str, result: &HybridResult) -> f32 {
    let q = query.to_ascii_lowercase();
    let mut hint = 0.0f32;
    if let Some(MetadataValue::String(kind)) = result.result.metadata.get("kind") {
        let k = kind.to_ascii_lowercase();
        if q.contains(&k) {
            hint += 0.3;
        }
    }
    if let Some(MetadataValue::String(path)) = result.result.metadata.get("path") {
        let p = path.to_ascii_lowercase();
        if p.contains("test") && q.contains("test") {
            hint += 0.3;
        }
        if p.contains("api") && (q.contains("api") || q.contains("endpoint")) {
            hint += 0.2;
        }
    }
    hint.min(1.0)
}

fn intent_kind_boost(intent: QueryIntent, result: &HybridResult) -> f32 {
    let kind = result
        .result
        .metadata
        .get("kind")
        .and_then(|v| match v {
            MetadataValue::String(s) => Some(s.to_ascii_lowercase()),
            _ => None,
        })
        .unwrap_or_default();
    match intent {
        QueryIntent::Tests if kind.contains("test") => 0.15,
        QueryIntent::Refactor if kind.contains("struct") || kind.contains("class") => 0.10,
        QueryIntent::Bugfix if kind.contains("function") || kind.contains("method") => 0.08,
        QueryIntent::ApiUsage if kind.contains("function") => 0.06,
        _ => 0.0,
    }
}

fn generation_context_boost(intent: QueryIntent, result: &HybridResult) -> f32 {
    let path = metadata_string(result, "path")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let kind = metadata_string(result, "kind")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let name = metadata_string(result, "name")
        .unwrap_or_default()
        .to_ascii_lowercase();
    match intent {
        QueryIntent::Tests if path.contains("test") || name.contains("test") => 0.18,
        QueryIntent::Bugfix if path.contains("test") => 0.08,
        QueryIntent::Refactor if kind.contains("trait") || kind.contains("interface") => 0.12,
        QueryIntent::ApiUsage if path.contains("api") || kind.contains("interface") => 0.14,
        QueryIntent::Explore => 0.0,
        _ => 0.04,
    }
}

fn apply_ranking_penalties(result: &mut HybridResult) {
    result.combined_score -= freshness_penalty(result);
    result.combined_score -= token_cost_penalty(result);
    result.combined_score -= generated_or_vendor_penalty(result);
}

fn freshness_penalty(result: &HybridResult) -> f32 {
    match metadata_string(result, "freshness")
        .unwrap_or_else(|| "unknown".to_string())
        .as_str()
    {
        "fresh" => 0.0,
        "warming" => 0.04,
        "partial" => 0.08,
        "stale" => 0.20,
        _ => 0.05,
    }
}

fn token_cost_penalty(result: &HybridResult) -> f32 {
    let content_len = result
        .result
        .content
        .as_ref()
        .map(|content| content.len())
        .unwrap_or(0);
    ((content_len as f32 / 4.0) / 8000.0).min(0.18)
}

fn generated_or_vendor_penalty(result: &HybridResult) -> f32 {
    let path = metadata_string(result, "path")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if path.contains("generated")
        || path.contains("vendor/")
        || path.contains("node_modules")
        || path.contains("target/")
    {
        0.35
    } else {
        0.0
    }
}

fn metadata_string(result: &HybridResult, key: &str) -> Option<String> {
    result.result.metadata.get(key).and_then(|v| match v {
        MetadataValue::String(s) => Some(s.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::str::FromStr;
    use std::sync::{Arc, Mutex};

    struct MockEmbedder {
        embeddings: Vec<Vec<f32>>,
    }

    #[async_trait]
    impl Embedder for MockEmbedder {
        async fn embed(&self, _text: &str) -> Result<Vec<f32>, crate::EmbeddingError> {
            Ok(vec![0.0; crate::EMBEDDING_DIMENSION])
        }

        async fn embed_batch(
            &self,
            _texts: &[&str],
        ) -> Result<Vec<Vec<f32>>, crate::EmbeddingError> {
            Ok(self.embeddings.clone())
        }

        fn provider(&self) -> crate::EmbeddingProvider {
            crate::EmbeddingProvider::Ollama
        }

        fn model(&self) -> &str {
            "mock"
        }
    }

    #[derive(Default)]
    struct MockVectorStore {
        upsert_batch_calls: Arc<Mutex<usize>>,
        search_results: Arc<Mutex<Vec<crate::SearchResult>>>,
        filtered_results: Arc<Mutex<Vec<crate::SearchResult>>>,
    }

    #[async_trait]
    impl VectorStore for MockVectorStore {
        async fn upsert(
            &self,
            _id: &str,
            _embedding: Vec<f32>,
            _metadata: HashMap<String, MetadataValue>,
        ) -> Result<(), crate::VectorError> {
            Ok(())
        }

        async fn upsert_batch(
            &self,
            documents: Vec<crate::schema::VectorDocument>,
        ) -> Result<usize, crate::VectorError> {
            *self.upsert_batch_calls.lock().expect("lock poisoned") += 1;
            Ok(documents.len())
        }

        async fn search(
            &self,
            _query: Vec<f32>,
            _k: usize,
        ) -> Result<Vec<crate::SearchResult>, crate::VectorError> {
            Ok(self.search_results.lock().expect("lock poisoned").clone())
        }

        async fn search_with_filter(
            &self,
            _query: Vec<f32>,
            _k: usize,
            _filter: HashMap<String, MetadataValue>,
        ) -> Result<Vec<crate::SearchResult>, crate::VectorError> {
            Ok(self.filtered_results.lock().expect("lock poisoned").clone())
        }

        async fn get(
            &self,
            _id: &str,
        ) -> Result<Option<crate::schema::VectorDocument>, crate::VectorError> {
            Ok(None)
        }

        async fn delete(&self, _id: &str) -> Result<bool, crate::VectorError> {
            Ok(false)
        }

        async fn delete_by_filter(
            &self,
            _filter: HashMap<String, MetadataValue>,
        ) -> Result<usize, crate::VectorError> {
            Ok(0)
        }

        async fn count(&self) -> Result<usize, crate::VectorError> {
            Ok(0)
        }

        async fn count_by_filter(
            &self,
            _filter: HashMap<String, MetadataValue>,
        ) -> Result<usize, crate::VectorError> {
            Ok(0)
        }

        async fn evict_stale_chunks_for_path(
            &self,
            _repository: &str,
            _path: &str,
            _branch: Option<&str>,
        ) -> Result<usize, crate::VectorError> {
            Ok(0)
        }

        async fn health_check(&self) -> Result<bool, crate::VectorError> {
            Ok(true)
        }
    }

    #[test]
    fn test_search_type_from_str() {
        assert_eq!(
            SearchType::from_str("semantic").unwrap(),
            SearchType::Semantic
        );
        assert_eq!(
            SearchType::from_str("vector").unwrap(),
            SearchType::Semantic
        );
        assert_eq!(
            SearchType::from_str("structural").unwrap(),
            SearchType::Structural
        );
        assert_eq!(
            SearchType::from_str("graph").unwrap(),
            SearchType::Structural
        );
        assert_eq!(SearchType::from_str("hybrid").unwrap(), SearchType::Hybrid);
        assert_eq!(
            SearchType::from_str("combined").unwrap(),
            SearchType::Hybrid
        );
        assert!(SearchType::from_str("unknown").is_err());
    }

    #[tokio::test]
    async fn test_index_documents_rejects_embedding_count_mismatch() {
        let vector_store = Arc::new(MockVectorStore::default());
        let embedder = Arc::new(MockEmbedder {
            embeddings: vec![vec![0.0; crate::EMBEDDING_DIMENSION]],
        });
        let search = HybridSearch::new(vector_store.clone(), embedder);
        let docs = vec![
            crate::schema::VectorDocument::new("a".to_string(), vec![], "alpha".to_string()),
            crate::schema::VectorDocument::new("b".to_string(), vec![], "beta".to_string()),
        ];

        let err = search
            .index_documents(docs)
            .await
            .expect_err("mismatched embeddings should fail");

        assert!(matches!(
            err,
            crate::VectorError::EmbeddingError(crate::EmbeddingError::InvalidResponse(_))
        ));
        assert_eq!(
            *vector_store
                .upsert_batch_calls
                .lock()
                .expect("lock poisoned"),
            0
        );
    }

    #[test]
    fn test_freshness_penalty_prefers_fresh_chunks() {
        let fresh = HybridResult {
            combined_score: 0.0,
            graph_context: None,
            result: crate::SearchResult {
                id: "fresh".to_string(),
                score: 0.9,
                metadata: HashMap::from([(
                    "freshness".to_string(),
                    MetadataValue::String("fresh".to_string()),
                )]),
                content: None,
            },
        };
        let stale = HybridResult {
            combined_score: 0.0,
            graph_context: None,
            result: crate::SearchResult {
                id: "stale".to_string(),
                score: 0.9,
                metadata: HashMap::from([(
                    "freshness".to_string(),
                    MetadataValue::String("stale".to_string()),
                )]),
                content: None,
            },
        };
        assert!(freshness_penalty(&fresh) < freshness_penalty(&stale));
    }

    #[test]
    fn test_rrf_preserves_freshness_penalty() {
        let mut fresh = HybridResult {
            combined_score: 0.5,
            graph_context: None,
            result: crate::SearchResult {
                id: "fresh".to_string(),
                score: 0.9,
                metadata: HashMap::from([(
                    "freshness".to_string(),
                    MetadataValue::String("fresh".to_string()),
                )]),
                content: None,
            },
        };
        let mut stale = HybridResult {
            combined_score: 0.5,
            graph_context: None,
            result: crate::SearchResult {
                id: "stale".to_string(),
                score: 0.9,
                metadata: HashMap::from([(
                    "freshness".to_string(),
                    MetadataValue::String("stale".to_string()),
                )]),
                content: None,
            },
        };
        apply_ranking_penalties(&mut fresh);
        apply_ranking_penalties(&mut stale);
        assert!(fresh.combined_score > stale.combined_score);
    }

    #[test]
    fn test_detect_intent_variants() {
        assert!(matches!(
            detect_intent("fix panic in parser"),
            QueryIntent::Bugfix
        ));
        assert!(matches!(
            detect_intent("refactor module layout"),
            QueryIntent::Refactor
        ));
        assert!(matches!(
            detect_intent("write tests for auth"),
            QueryIntent::Tests
        ));
        assert!(matches!(
            detect_intent("api usage for search"),
            QueryIntent::ApiUsage
        ));
    }

    #[tokio::test]
    async fn test_search_across_repositories_filtered() {
        let vector_store = Arc::new(MockVectorStore::default());
        *vector_store.search_results.lock().expect("lock poisoned") = vec![
            crate::SearchResult {
                id: "1".to_string(),
                score: 0.9,
                metadata: HashMap::from([(
                    "repository".to_string(),
                    MetadataValue::String("/r1".to_string()),
                )]),
                content: Some("a".to_string()),
            },
            crate::SearchResult {
                id: "2".to_string(),
                score: 0.8,
                metadata: HashMap::from([(
                    "repository".to_string(),
                    MetadataValue::String("/r2".to_string()),
                )]),
                content: Some("b".to_string()),
            },
        ];
        let embedder = Arc::new(MockEmbedder {
            embeddings: vec![vec![0.0; crate::EMBEDDING_DIMENSION]],
        });
        let search = HybridSearch::new(vector_store, embedder);

        let repos = vec!["/r2".to_string(), "/r3".to_string()];
        let results = search
            .search_across_repositories("query", Some(&repos), 5)
            .await
            .expect("search should succeed");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].result.id, "2");
    }

    #[tokio::test]
    async fn test_search_in_repository_and_branch() {
        let vector_store = Arc::new(MockVectorStore::default());
        *vector_store.filtered_results.lock().expect("lock poisoned") = vec![crate::SearchResult {
            id: "branch-hit".to_string(),
            score: 0.75,
            metadata: HashMap::new(),
            content: None,
        }];
        let embedder = Arc::new(MockEmbedder {
            embeddings: vec![vec![0.0; crate::EMBEDDING_DIMENSION]],
        });
        let search = HybridSearch::new(vector_store, embedder);
        let results = search
            .search_in_repository_and_branch("query", "/repo", "main", 3)
            .await
            .expect("search should succeed");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].result.id, "branch-hit");
    }
}
