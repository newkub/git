---
name: git-cli
description: Wrikka git — git dashboard (interactive ratatui TUI + scriptable CLI over the shared wrikka-git crate)
related:
  - follow-agents-md
  - follow-monorepo
---

# AGENTS.md — apps/git

## Goal

Standalone git dashboard — interactive ratatui TUI plus a scriptable
CLI over the shared `wrikka-git` crate, clean architecture. See
`README.md` for the full surface.

## Scope

- Standalone crate: own `Cargo.toml` + `Cargo.lock` — NOT a bun/moon
  workspace and NOT part of the root cargo workspace.
- Entry points: `src/lib.rs` + `src/main.rs`.

## Rules

- Keep the clean-architecture layering; `domain/` stays pure.
- Path deps resolve to `../../packages/rs-lib-*` inside the platform
  checkout — a standalone clone cannot build. `src/mcp/` is the MCP
  stdio server (`git mcp`, JSON-RPC 2.0 over stdio).

## Expected Outcome

- `cargo test` green once the broken path deps above are resolved.
