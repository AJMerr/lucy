//! All integration tests for this crate, built as a single binary so the
//! workspace's dependencies are linked once instead of once per test file.

mod add_model;
mod agent;
mod chat;
mod commands;
mod inline_pictures;
mod markdown;
mod mcp_add;
mod mcp_host;
mod memory_command;
mod remote;
mod remote_commands;
mod service;
mod spawn;
mod tasks_command;
mod tool_display;
