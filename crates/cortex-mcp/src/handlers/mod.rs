//! Tool implementation groups (bodies) for CortexHandler.
//!
//! Goal: shrink the god-object in handler.rs by moving per-category
//! tool logic here while keeping thin #[tool] declarations + router
//! in the main `#[tool_router] impl CortexHandler`.
//!
//! Each submodule exposes `pub(crate) async fn the_tool(h: &crate::handler::CortexHandler, req: ...)`
//! or similar. The handler methods delegate to these.

pub(crate) mod capsule;
pub(crate) mod ctx;
pub(crate) mod fix_task;
pub(crate) mod impact;
pub(crate) mod memory;
pub(crate) mod telemetry;
pub(crate) mod watch;
