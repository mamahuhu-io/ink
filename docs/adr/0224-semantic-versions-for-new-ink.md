# ADR 0224: Semantic versions for the new Ink application

Status: Accepted

## Context

The owner selected 2.0.0 for the rewritten application, distinguishing it from older public Ink 1.x releases. The prepared production profile in ADR-0223 used calendar tags, and native Alpha discovery and downgrade recovery still expected historical calendar versions.

## Decision

Supersede only the calendar-version portion of ADR-0223. Start the source application at 2.0.0, synchronizing package.json, Cargo.toml, the Cargo.lock root and tauri.conf.json. Official Stable tags use vMAJOR.MINOR.PATCH; Alpha uses vMAJOR.MINOR.PATCH-alpha.N. The release profile accepts canonical numeric components within u32, major >= 2 and positive Alpha sequences. No dependency is added.

Keep independent ink-v2 feeds, existing signing and application identities, immutable artifacts and all distribution-rights blockers. Native Alpha discovery recognizes new tags and prioritizes numeric semantic versions over publication time. Remove historical calendar downgrade recovery and retain Tauri's default newer-version comparison. Old application/data migration is not inferred from version ordering.

## Consequences

Official release scripts, workflow filters, docs and regression tests use the same policy. Temporary test tags and historical/private CircleCI calendar tooling remain separate; the latter is not the public 2.x release path. Dates belong in release notes rather than application versions. No tag, GitHub release or repository publication is created by this change.
