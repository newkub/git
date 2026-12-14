//! # `git`
//!
//! Standalone git dashboard — ratatui TUI + non-interactive subcommands.
//! Clean Architecture: `domain` → `application` (use cases + ports) →
//! `adapters` (git CLI via wrikka-git, JSON settings) → `presentation` (TUI).

pub mod adapters;
pub mod application;
pub mod domain;
pub mod mcp;
pub mod presentation;
pub mod shared;
