//! All integration tests for this crate, built as a single binary so the
//! workspace's dependencies are linked once instead of once per test file.

mod approvals;
mod config;
mod config_patch;
mod context;
mod generate;
mod images;
mod mcp_remote;
mod memory;
mod os_keyring;
mod persona;
mod policy;
mod provider;
mod remote;
mod schedules;
mod secrets;
mod server;
mod sessions;
mod settings;
