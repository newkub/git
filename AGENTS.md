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
- Known gap (deps audit, `.agents/reports/deps-audit.md`):
  `ratatui-ui` and `wrikka-git` path deps point at
  `../packages/packages/rs-lib-*`, which does not exist — the crate
  cannot build until the rs-lib sources land or the deps are removed.

## Expected Outcome

- `cargo test` green once the broken path deps above are resolved.
