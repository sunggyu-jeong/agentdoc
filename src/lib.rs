//! AgentDoc: deterministic generator for tool-agnostic AI agent instruction
//! documents. The binary is a thin wrapper around this library so the same
//! logic is exercised by integration tests.

pub mod app;
pub mod cli;
pub mod commands;
pub mod detectors;
pub mod fsutil;
pub mod models;
pub mod render;
pub mod wizard;
