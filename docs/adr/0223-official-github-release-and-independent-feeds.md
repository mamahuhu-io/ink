# ADR 0223: Official GitHub releases and independent Ink feeds

Status: Accepted for preparation; formal publication pending owner acceptance and distribution review

## Context

The owner authorized preparation of the new application's official release configuration after four-platform temporary builds and a macOS ARM64 online upgrade passed. The existing public Ink repository represents an older application. Private history must not be published, and existing installations must not receive an unvalidated automatic migration.

## Decision

Use a reviewed clean source snapshot in `mamahuhu-io/ink`, with GitHub Actions owning that public repository's calendar-tag native builds, macOS signing/notarization and Release publication. Keep private Codeup/CircleCI validation and delivery independent. This supersedes the public-release scope of ADR-0172 and the production-configuration deferral in ADR-0222; it does not replace private CI or change ADR-0184 application identity.

Retain Tauri v2 updater behavior and the existing signing public key. Enable its interface, inject official compile-time routes only in the release profile, and use independent `ink-v2` Stable/Alpha feeds plus prefixed metadata asset names. Do not publish legacy updater metadata names. Source builds retain unsigned-artifact configuration and require no production secrets.

Require explicit third-party distribution review before official builds and publication. tldraw production entitlement, IronCalc workbook provenance and cross-platform notices are unresolved; a passing temporary build does not resolve them. Publish complete assets before monotonically advancing channels; retries reuse immutable published source/metadata.

## Consequences

This preparation creates no formal repository or release and changes no existing public repository. Old-version manual/data migration and non-ARM64 native upgrade acceptance remain separate work. The owner must enable private security reporting and repository permissions when launching. See RELEASING.md for operational details.
