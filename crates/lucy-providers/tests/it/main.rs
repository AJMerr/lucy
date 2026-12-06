//! All integration tests for this crate, built as a single binary so the
//! workspace's dependencies are linked once instead of once per test file.

mod anthropic;
mod generate;
mod models;
mod openai_compat;
