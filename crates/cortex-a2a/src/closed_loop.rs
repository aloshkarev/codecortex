//! Closed-loop SDD workflow: stages, stop rules, idempotency, write-scope gate.
//!
//! Stages follow the orchestrator sequence (plan §2.3). Stop rules (§2.5) are
//! evaluated in code, not as documentation. External roles (testbed / DPI /
//! correlator / implementer) wait for `send_message` rather than inventing
//! results in-process.

use crate::roles::AgentRole;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

pub const MAX_IMPLEMENTER_ATTEMPTS: u32 = 3;
pub const MAX_INDEX_REPAIR_ATTEMPTS: u32 = 2;
pub const MAX_CYCLE_ATTEMPTS: u32 = 3;

pub const WORKFLOW_CLOSED_LOOP_SDD: &str = "closed_loop_sdd";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosedLoopStage {
    Plan,
    Testbed,
    Dpi,
    TemporalCorrelate,
    IndexGuard,
    BuildFixTask,
    Implement,
    Validate,
    Done,
    Stopped,
}

impl ClosedLoopStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Testbed => "testbed",
            Self::Dpi => "dpi",
            Self::TemporalCorrelate => "temporal_correlate",
            Self::IndexGuard => "index_guard",
            Self::BuildFixTask => "build_fix_task",
            Self::Implement => "implement",
            Self::Validate => "validate",
            Self::Done => "done",
            Self::Stopped => "stopped",
        }
    }

    pub fn waiting_role(self) -> Option<AgentRole> {
        match self {
            Self::Testbed => Some(AgentRole::TestbedRunner),
            Self::Dpi => Some(AgentRole::DpiSpecialist),
            Self::TemporalCorrelate => Some(AgentRole::TemporalCorrelator),
            Self::Implement => Some(AgentRole::Implementer),
            Self::Validate => Some(AgentRole::Validator),
            Self::IndexGuard | Self::BuildFixTask => Some(AgentRole::Analyzer),
            Self::Plan => Some(AgentRole::Gateway),
            Self::Done | Self::Stopped => None,
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Stopped)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Plan => Self::Testbed,
            Self::Testbed => Self::Dpi,
            Self::Dpi => Self::TemporalCorrelate,
            Self::TemporalCorrelate => Self::IndexGuard,
            Self::IndexGuard => Self::BuildFixTask,
            Self::BuildFixTask => Self::Implement,
            Self::Implement => Self::Validate,
            Self::Validate => Self::Done,
            Self::Done | Self::Stopped => self,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    MaxImplementerAttempts,
    IndexUnfreshAfterRepairs,
    ClockModelSuspicion,
    MaxCycleAttempts,
    WriteScopeMissing,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MaxImplementerAttempts => "max_implementer_attempts",
            Self::IndexUnfreshAfterRepairs => "index_unfresh_after_repairs",
            Self::ClockModelSuspicion => "clock_model_suspicion",
            Self::MaxCycleAttempts => "max_cycle_attempts",
            Self::WriteScopeMissing => "write_scope_missing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CycleDecision {
    Continue,
    RedirectToCorrelator,
    Stop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CycleState {
    pub cycle_id: String,
    pub task_id: String,
    pub attempt: u32,
    pub stage: ClosedLoopStage,
    pub implementer_attempts: u32,
    pub index_repair_attempts: u32,
    pub last_regression_metric: Option<f64>,
    pub last_health_score: Option<f64>,
    pub symbol_refs: Vec<String>,
    pub include_paths: Vec<String>,
    pub freshness: String,
    pub regression_improved: bool,
    pub health_score_changed: bool,
    pub regression_detected: bool,
    pub stop_reason: Option<StopReason>,
    pub cached: bool,
}

impl CycleState {
    pub fn new(cycle_id: impl Into<String>, task_id: impl Into<String>, attempt: u32) -> Self {
        Self {
            cycle_id: cycle_id.into(),
            task_id: task_id.into(),
            attempt,
            stage: ClosedLoopStage::Plan,
            implementer_attempts: 0,
            index_repair_attempts: 0,
            last_regression_metric: None,
            last_health_score: None,
            symbol_refs: Vec::new(),
            include_paths: Vec::new(),
            freshness: "unknown".to_string(),
            regression_improved: false,
            health_score_changed: false,
            regression_detected: false,
            stop_reason: None,
            cached: false,
        }
    }
}

pub fn blackboard_key(cycle_id: &str, suffix: &str) -> String {
    format!("cycle/{cycle_id}/{suffix}")
}

pub fn idempotency_key(cycle_id: &str, task_id: &str, attempt: u32) -> String {
    format!("{cycle_id}/{task_id}/{attempt}")
}

/// Deterministic task UUID so cycle state survives orchestrator restart.
pub fn closed_loop_task_uuid(cycle_id: &str, task_id: &str, attempt: u32) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        idempotency_key(cycle_id, task_id, attempt).as_bytes(),
    )
}

/// Deterministic context UUID derived from `cycle_id`.
pub fn closed_loop_context_uuid(cycle_id: &str) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!("closed_loop_ctx:{cycle_id}").as_bytes(),
    )
}

pub fn implementer_may_start(
    include_paths: &[String],
    write_scope_required: bool,
) -> Result<(), StopReason> {
    if write_scope_required && include_paths.iter().all(|p| p.trim().is_empty()) {
        Err(StopReason::WriteScopeMissing)
    } else {
        Ok(())
    }
}

/// Evaluate §2.5 stop rules. Returns `Stop` with a reason, a correlator redirect,
/// or `Continue`.
pub fn evaluate_stop(state: &CycleState) -> (CycleDecision, Option<StopReason>) {
    if state.attempt > MAX_CYCLE_ATTEMPTS {
        return (CycleDecision::Stop, Some(StopReason::MaxCycleAttempts));
    }
    if state.implementer_attempts >= MAX_IMPLEMENTER_ATTEMPTS && !state.regression_improved {
        return (
            CycleDecision::Stop,
            Some(StopReason::MaxImplementerAttempts),
        );
    }
    if state.index_repair_attempts >= MAX_INDEX_REPAIR_ATTEMPTS
        && !state.freshness.eq_ignore_ascii_case("fresh")
    {
        return (
            CycleDecision::Stop,
            Some(StopReason::IndexUnfreshAfterRepairs),
        );
    }
    if state.regression_detected && !state.health_score_changed {
        return (CycleDecision::Stop, Some(StopReason::ClockModelSuspicion));
    }
    if state.symbol_refs.is_empty()
        && matches!(
            state.stage,
            ClosedLoopStage::BuildFixTask | ClosedLoopStage::Implement
        )
    {
        return (CycleDecision::RedirectToCorrelator, None);
    }
    (CycleDecision::Continue, None)
}

pub fn apply_decision(state: &mut CycleState, decision: CycleDecision, reason: Option<StopReason>) {
    match decision {
        CycleDecision::Stop => {
            state.stage = ClosedLoopStage::Stopped;
            state.stop_reason = reason;
        }
        CycleDecision::RedirectToCorrelator => {
            state.stage = ClosedLoopStage::TemporalCorrelate;
        }
        CycleDecision::Continue => {}
    }
}

/// Advance one explicit stage transition after an external `send_message`.
pub fn advance_after_external(state: &mut CycleState) -> ClosedLoopStage {
    let (decision, reason) = evaluate_stop(state);
    if decision != CycleDecision::Continue {
        apply_decision(state, decision, reason);
        return state.stage;
    }
    if state.stage == ClosedLoopStage::BuildFixTask
        && implementer_may_start(&state.include_paths, true).is_err()
    {
        state.stage = ClosedLoopStage::Stopped;
        state.stop_reason = Some(StopReason::WriteScopeMissing);
        return state.stage;
    }
    state.stage = state.stage.next();
    state.stage
}

pub fn cycle_result_json(state: &CycleState) -> Value {
    json!({
        "workflow": WORKFLOW_CLOSED_LOOP_SDD,
        "cycle_id": state.cycle_id,
        "task_id": state.task_id,
        "attempt": state.attempt,
        "stage": state.stage.as_str(),
        "stop_reason": state.stop_reason.map(StopReason::as_str),
        "waiting_role": state.stage.waiting_role().map(|r| r.as_str()),
        "include_paths": state.include_paths,
        "freshness": state.freshness,
        "cached": state.cached,
        "blackboard": {
            "plan": blackboard_key(&state.cycle_id, "plan"),
            "testbed_manifest": blackboard_key(&state.cycle_id, "testbed/latest/manifest"),
            "airpulse": blackboard_key(&state.cycle_id, "airpulse/latest"),
            "traceweaver": blackboard_key(&state.cycle_id, "traceweaver/latest"),
            "cortex": blackboard_key(&state.cycle_id, "cortex/latest"),
            "task": blackboard_key(&state.cycle_id, &format!("tasks/{}", state.task_id)),
            "verdict": blackboard_key(&state.cycle_id, "verdict"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> CycleState {
        CycleState::new("cycle-1", "task-1", 1)
    }

    #[test]
    fn stages_follow_sdd_sequence() {
        let mut stage = ClosedLoopStage::Plan;
        let expected = [
            ClosedLoopStage::Testbed,
            ClosedLoopStage::Dpi,
            ClosedLoopStage::TemporalCorrelate,
            ClosedLoopStage::IndexGuard,
            ClosedLoopStage::BuildFixTask,
            ClosedLoopStage::Implement,
            ClosedLoopStage::Validate,
            ClosedLoopStage::Done,
        ];
        for next in expected {
            stage = stage.next();
            assert_eq!(stage, next);
        }
        assert_eq!(
            ClosedLoopStage::Testbed.waiting_role(),
            Some(AgentRole::TestbedRunner)
        );
        assert_eq!(
            ClosedLoopStage::Dpi.waiting_role(),
            Some(AgentRole::DpiSpecialist)
        );
        assert_eq!(
            ClosedLoopStage::TemporalCorrelate.waiting_role(),
            Some(AgentRole::TemporalCorrelator)
        );
        assert_eq!(
            ClosedLoopStage::Implement.waiting_role(),
            Some(AgentRole::Implementer)
        );
    }

    #[test]
    fn stop_after_three_implementer_attempts_without_improvement() {
        let mut state = base();
        state.stage = ClosedLoopStage::Validate;
        state.implementer_attempts = 3;
        state.regression_improved = false;
        let (decision, reason) = evaluate_stop(&state);
        assert_eq!(decision, CycleDecision::Stop);
        assert_eq!(reason, Some(StopReason::MaxImplementerAttempts));
        apply_decision(&mut state, decision, reason);
        assert_eq!(state.stage, ClosedLoopStage::Stopped);
        assert!(
            !matches!(
                state.stage,
                ClosedLoopStage::Implement | ClosedLoopStage::Validate
            ) || state.stage.is_terminal()
        );
    }

    #[test]
    fn stop_when_index_still_stale_after_two_repairs() {
        let mut state = base();
        state.index_repair_attempts = 2;
        state.freshness = "stale".to_string();
        let (decision, reason) = evaluate_stop(&state);
        assert_eq!(decision, CycleDecision::Stop);
        assert_eq!(reason, Some(StopReason::IndexUnfreshAfterRepairs));
    }

    #[test]
    fn findings_without_symbol_refs_go_to_correlator_not_implementer() {
        let mut state = base();
        state.stage = ClosedLoopStage::BuildFixTask;
        state.symbol_refs.clear();
        let (decision, reason) = evaluate_stop(&state);
        assert_eq!(decision, CycleDecision::RedirectToCorrelator);
        assert_eq!(reason, None);
        apply_decision(&mut state, decision, reason);
        assert_eq!(state.stage, ClosedLoopStage::TemporalCorrelate);
        assert_ne!(state.stage, ClosedLoopStage::Implement);
    }

    #[test]
    fn unchanged_health_score_with_regression_stops_for_clock_model() {
        let mut state = base();
        state.regression_detected = true;
        state.health_score_changed = false;
        let (decision, reason) = evaluate_stop(&state);
        assert_eq!(decision, CycleDecision::Stop);
        assert_eq!(reason, Some(StopReason::ClockModelSuspicion));
    }

    #[test]
    fn implementer_without_include_paths_does_not_start() {
        assert_eq!(
            implementer_may_start(&[], true),
            Err(StopReason::WriteScopeMissing)
        );
        assert!(implementer_may_start(&["crates/foo/src/".to_string()], true).is_ok());
        assert!(implementer_may_start(&[], false).is_ok());
    }

    #[test]
    fn advance_stops_instead_of_looping_when_attempts_exhausted() {
        let mut state = base();
        state.stage = ClosedLoopStage::Implement;
        state.implementer_attempts = 3;
        state.regression_improved = false;
        let stage = advance_after_external(&mut state);
        assert_eq!(stage, ClosedLoopStage::Stopped);
        assert_eq!(state.stop_reason, Some(StopReason::MaxImplementerAttempts));
        let again = advance_after_external(&mut state);
        assert_eq!(again, ClosedLoopStage::Stopped);
    }

    #[test]
    fn idempotency_key_is_stable() {
        assert_eq!(
            idempotency_key("c1", "t1", 2),
            idempotency_key("c1", "t1", 2)
        );
        assert_ne!(
            idempotency_key("c1", "t1", 1),
            idempotency_key("c1", "t1", 2)
        );
    }

    #[test]
    fn closed_loop_task_uuid_is_stable_for_logical_key() {
        assert_eq!(
            closed_loop_task_uuid("c1", "t1", 2),
            closed_loop_task_uuid("c1", "t1", 2)
        );
        assert_ne!(
            closed_loop_task_uuid("c1", "t1", 1),
            closed_loop_task_uuid("c1", "t1", 2)
        );
        assert_ne!(
            closed_loop_context_uuid("c1"),
            closed_loop_context_uuid("c2")
        );
    }
}
