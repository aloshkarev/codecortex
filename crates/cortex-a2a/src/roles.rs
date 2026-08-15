use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// CodeCortex agent role in the hybrid A2A topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRole {
    Gateway,
    Indexer,
    Analyzer,
    PatchPlanner,
    PrReviewer,
    Validator,
    TestbedRunner,
    DpiSpecialist,
    TemporalCorrelator,
    Implementer,
}

impl AgentRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gateway => "gateway",
            Self::Indexer => "indexer",
            Self::Analyzer => "analyzer",
            Self::PatchPlanner => "patch_planner",
            Self::PrReviewer => "pr_reviewer",
            Self::Validator => "validator",
            Self::TestbedRunner => "testbed_runner",
            Self::DpiSpecialist => "dpi_specialist",
            Self::TemporalCorrelator => "temporal_correlator",
            Self::Implementer => "implementer",
        }
    }

    pub fn all() -> &'static [AgentRole] {
        &[
            AgentRole::Gateway,
            AgentRole::Indexer,
            AgentRole::Analyzer,
            AgentRole::PatchPlanner,
            AgentRole::PrReviewer,
            AgentRole::Validator,
            AgentRole::TestbedRunner,
            AgentRole::DpiSpecialist,
            AgentRole::TemporalCorrelator,
            AgentRole::Implementer,
        ]
    }

    /// Only [`AgentRole::Implementer`] may write product code. PatchPlanner stays read-only.
    pub fn may_write(self) -> bool {
        matches!(self, Self::Implementer)
    }

    /// Implementer tasks must carry a non-empty `include_paths` write scope.
    pub fn write_scope_required(self) -> bool {
        matches!(self, Self::Implementer)
    }
}

impl fmt::Display for AgentRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AgentRole {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "gateway" => Ok(Self::Gateway),
            "indexer" => Ok(Self::Indexer),
            "analyzer" => Ok(Self::Analyzer),
            "patch_planner" | "patch-planner" | "patchplanner" => Ok(Self::PatchPlanner),
            "pr_reviewer" | "pr-reviewer" | "prreviewer" => Ok(Self::PrReviewer),
            "validator" => Ok(Self::Validator),
            "testbed_runner" | "testbed-runner" | "testbedrunner" => Ok(Self::TestbedRunner),
            "dpi_specialist" | "dpi-specialist" | "dpispecialist" => Ok(Self::DpiSpecialist),
            "temporal_correlator" | "temporal-correlator" | "temporalcorrelator" => {
                Ok(Self::TemporalCorrelator)
            }
            "implementer" => Ok(Self::Implementer),
            other => Err(format!("unknown agent role: {other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_roles_round_trip_as_str_and_from_str() {
        for role in AgentRole::all() {
            let s = role.as_str();
            let parsed: AgentRole = s.parse().expect(s);
            assert_eq!(parsed, *role, "round-trip {s}");
            assert_eq!(parsed.to_string(), s);
        }
    }

    #[test]
    fn new_closed_loop_roles_parse_and_are_listed() {
        let expected = [
            "testbed_runner",
            "dpi_specialist",
            "temporal_correlator",
            "implementer",
        ];
        for name in expected {
            let role: AgentRole = name.parse().unwrap_or_else(|_| panic!("parse {name}"));
            assert!(
                AgentRole::all().contains(&role),
                "{name} missing from AgentRole::all()"
            );
            assert_eq!(role.as_str(), name);
        }
        assert!(
            AgentRole::all().len() >= 10,
            "expected original six plus four closed-loop roles"
        );
    }

    #[test]
    fn only_implementer_may_write() {
        for role in AgentRole::all() {
            if *role == AgentRole::Implementer {
                assert!(role.may_write(), "Implementer must have write permission");
                assert!(
                    role.write_scope_required(),
                    "Implementer must require write scope"
                );
            } else {
                assert!(!role.may_write(), "{role} must stay read-only");
                assert!(
                    !role.write_scope_required() || *role == AgentRole::Implementer,
                    "{role} must not require write scope"
                );
            }
        }
        assert!(!AgentRole::PatchPlanner.may_write());
    }
}
