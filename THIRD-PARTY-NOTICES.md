# Third-party notices

Ink source is licensed under AGPL-3.0 (see [LICENSE](LICENSE)). Third-party software, fonts, themes and brand assets retain their respective licenses and trademarks. Ink's license does not relicense those materials. See also [trademarks.md](trademarks.md).

## Dependency inventories

- [npm production dependencies](third-party/npm-licenses.json): installed versions, declared licenses and references to bundled license/notice texts.
- [Rust locked dependencies across all targets](third-party/rust-licenses.json): complete locked package metadata, including build and optional dependencies; the application root is excluded.
- [Bundled license texts](third-party/licenses/): available license/notice files (line endings and trailing whitespace normalized), deduplicated by SHA-256. Original filenames are recorded in each inventory.
- [Unresolved distribution review](third-party/release-review.json): explicit blockers. Inventory collection is not a grant of rights or a completed license compatibility review.

These inventories were collected on 2026-12-06 from the locked installed dependency sources. Runtime and build dependencies may both appear. They must be refreshed when dependencies change. Some packages do not ship a license file; a manifest declaration alone does not replace any required attribution text. All Cargo.lock packages are covered by the Rust inventory. System-provided libraries remain under their respective operating-system licenses.

## Distribution review

**IronCalc workbook 0.5.7** omits a license field in its npm manifest. The official registry artifact and all 48 installed files were verified; its README matches the same-period official upstream source, and manifests differ only in release version and the published WASM dependency substitution. The upstream project grants MIT OR Apache-2.0, whose historical texts are bundled and referenced in the npm inventory. See [review evidence](third-party/workbook-license-review.json). The npm gitHead is not reachable in current upstream history; this review does not claim an exact gitHead match.

The Rust inventory covers all locked target packages and retains bundled legal texts, AUTHORS/COPYRIGHT, vendored notices and upstream evidence where crates omit standalone license files. Where an OR expression permits MIT or Apache-2.0, those permissive alternatives are available; MPL-2.0 components retain their notices and public source links. No license statement changes the original license of a dependency.

## Fonts and themes

The active Inter, JetBrains Mono and IBM Plex Mono packages are distributed under SIL OFL-1.1; their copyright notices and license texts are referenced in the npm inventory. Reserved font names remain with their owners.

The Vue/Typora theme resources preserve their existing notices under `docs/themes/vue/` and `docs/themes/vue-package/`: Apache-2.0 theme attribution, Source Sans OFL notices and Roboto Mono Apache notices. These notices must accompany redistribution of those resources.

The unused RefactoringSans font has no confirmed redistribution grant and is excluded from the public source export. Historical sponsor logos are likewise excluded; files remain in the private source repository.

## Brand assets

AI provider marks remain the property of their respective owners. Their sources are recorded in [public/ai-agent-icons/SOURCES.md](public/ai-agent-icons/SOURCES.md). They identify integrations and do not imply endorsement or a transfer of trademark rights. Root application artwork and upstream branding boundaries are documented in `trademarks.md`. Asset-specific source links are provenance records, not substitutes for applicable permission.

## Public release policy

The official release workflow checks `third-party/release-review.json` before building or publishing. Resolve an item only after recording actual evidence and implementing any required configuration; do not clear entries to bypass a failed release. Publishing the new formal repository and distributing signed application binaries remain separate owner decisions.
