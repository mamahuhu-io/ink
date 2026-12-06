# ADR 0225: Remove embedded whiteboards from Ink 2.0.0

Status: Accepted

## Context

Ink is a local Markdown editor focused on writing and portable documents. The owner chose to remove the embedded whiteboard before the first formal release, without a legacy document compatibility layer or a replacement canvas SDK. The existing SDK required a separate production entitlement that the project does not hold.

## Decision

Supersede ADR-0107's whiteboard support. Remove the canvas component, slash command, block schema, Markdown codec, runtime guards, styles, telemetry exception filtering and dedicated tests. Remove the SDK/assets and exclusively required transitive dependencies from the locked graph and active third-party inventories. Remove whiteboard translations and theme aliases. Preserve shared Markdown, Mermaid, HTML, formula, attachment and ordinary context-menu behavior.

There is no migration, fallback renderer, compatibility block or canvas data export feature. Unknown fenced languages are handled by the ordinary Markdown/code-block implementation. Historical ADRs and release notes remain historical evidence, not supported-feature declarations.

## Consequences

The new 2.0.0 source and rebuilt artifacts no longer contain the whiteboard SDK or require its production key. This does not alter rights or contents of previously uploaded test assets. Other distribution review blockers remain independently enforced. Validation is focused on affected editor paths, dependency/artifact absence and build integrity; this decision creates no formal release or public repository update.
