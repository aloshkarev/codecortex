//! CodeCortex End-to-End (E2E) Test Suite Root
//!
//! Exposes harness, helper utilities, oracles, fixtures, and 5-tier test modules.

pub mod fixtures;
pub mod harness;
pub mod helpers;
pub mod oracles;

pub mod tier1_feature_coverage;
pub mod tier2_boundary_corner;
pub mod tier3_pairwise_combos;
pub mod tier4_real_world_workloads;
pub mod tier5_adversarial;
