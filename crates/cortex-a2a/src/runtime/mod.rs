//! In-process role runners and gateway dispatch.

mod context;
mod external;
mod gateway;
mod runners;
mod supervisor;
mod workflow;

pub use external::{
    a2a_message_send_url, a2a_task_url, api_base_from_agent_card_url, normalize_a2a_base_path,
    send_and_collect_replies,
};

pub use context::RoleContext;
pub use gateway::RoleGateway;
pub use runners::{RoleRunner, build_runners};
pub use supervisor::BusSupervisor;
pub use workflow::WorkflowEngine;
