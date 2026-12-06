# Official releases

The official clean repository is `mamahuhu-io/ink`. Its GitHub Actions workflow builds signed native updater payloads and publishes complete Releases before advancing independent Ink feeds. Temporary four-platform builds and a macOS ARM64 A → B upgrade were verified separately; see [RELEASE-TESTING.md](RELEASE-TESTING.md). The reviewed dependency/license evidence is recorded in [third-party notices](../THIRD-PARTY-NOTICES.md). Actual Actions results and published assets, rather than this configuration alone, establish release completion.

## Ownership and tags

Private Codeup development keeps its existing CircleCI validation and release infrastructure. The clean public repository uses `.github/workflows/release-production.yml` for official native releases. Export current reviewed source as a new root commit; never push private history to a second remote.

The first official application version is `2.0.0`. Stable tags use `vMAJOR.MINOR.PATCH` (for example `v2.0.0`); Alpha tags use `vMAJOR.MINOR.PATCH-alpha.N` (for example `v2.0.0-alpha.1`). Numeric parts must be canonical unsigned 32-bit integers, the major version must be at least 2, and Alpha sequences start at 1. Leading zeros, build metadata and other prerelease labels are rejected. The tagged commit must belong to `main`. The workflow is restricted to `mamahuhu-io/ink`; tags in forks or the temporary repository cannot publish official builds.

Four builds produce macOS ARM64/Intel DMGs and signed v2 update archives, Windows x64 NSIS installer/update, and Linux x64 AppImage, DEB and RPM. macOS additionally requires Developer ID signing, notarization, stapling and Gatekeeper validation. Windows/Linux updater signatures are required; OS signing is not required by this profile.

Use PATCH for fixes (`2.0.1`), MINOR for compatible features (`2.1.0`) and MAJOR for the next product generation or incompatible contracts (`3.0.0`). Record release dates in release notes. Keep the frontend package, Cargo package/lock root and Tauri source versions synchronized when advancing the source version. The temporary `ink-test-v0.1.x` profile remains independent.

The native updater uses ordinary version ordering and cannot apply the historical calendar downgrade recovery. Alpha discovery selects the greatest numeric version/sequence; a later publication of an older version cannot replace it. Legacy calendar scripts/private CircleCI release jobs are retained as historical/private infrastructure; they do not produce this public 2.x release profile.

## Credentials

Configure `TAURI_SIGNING_PRIVATE_KEY` and, when applicable, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` in the new repository. They must match the public key in `src/shared/releaseDistribution.json`; the existing updater key was verified in the temporary test repository. Keep a secure offline backup: changing the key requires an explicit installed-client migration.

macOS also requires `APPLE_CERTIFICATE` (Base64 PKCS#12 including private key), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific password), and `APPLE_TEAM_ID`. Certificates are imported into an ephemeral keychain and deleted after the build. Never commit credentials or include them in source exports.

The whiteboard SDK and its assets have been removed from the 2.0.0 source and dependency graph. No whiteboard production key is required for this source. Other unresolved third-party review items remain enforced.

## Build profile and online updates

`src/shared/releaseDistribution.json` owns official repository identity, public links, public key and feed namespace. `scripts/release-production.mjs prepare` changes only the disposable build checkout: semantic version, signed updater artifacts and channel-specific endpoints. Ordinary source builds keep updater artifacts disabled so contributors do not need signing secrets. Official builds inject Rust release API/base URLs at compile time; unsigned community builds do not silently acquire production routing.

The update policy enables the existing update interface and automatic checks. No update protocol has been replaced. Official releases preserve application identifier `io.mamahuhu.ink`; the temporary app remains `io.mamahuhu.ink.test`.

New channel feeds are:

- Stable: `https://raw.githubusercontent.com/mamahuhu-io/ink/main/.github/update-channel/ink-v2/stable/latest.json`
- Alpha: `https://raw.githubusercontent.com/mamahuhu-io/ink/main/.github/update-channel/ink-v2/alpha/latest.json`

Release metadata assets are `ink-v2-stable-latest.json` and `ink-v2-alpha-latest.json`. Do not upload legacy `latest.json` or `alpha-latest.json` assets or redirect the old feed to the new application. Older Ink installations must not be offered an untested migration through automatic updates. Reusing a key or bundle identifier does not establish data compatibility: back up old user data and validate manual migration separately.

## Publication and recovery

All native builds must succeed before publication. Metadata requires four nonempty signed update payload pairs and both DMGs. The workflow creates a draft, uploads assets and SHA256SUMS, then publishes it; only Stable becomes GitHub's latest release. It advances the independent channel only after publication. Versions advance monotonically, and a single concurrency group serializes releases.

A retry of an already published tag verifies `source.json` against the same repository/tag/commit and reuses the published metadata. It cannot replace public payloads with a new build. A failed feed update can be retried after correcting access without rebuilding clients or republishing a different binary under the same version. GitHub raw caching can delay visibility; verify the feed and each referenced payload before announcing availability.

The workflow is release packaging, not a substitute for the normal CI quality gates. Keep validation required for the tagged source. No formal release has passed those gates merely because the temporary profile worked.

## Owner checklist before public launch

1. Resolve every distribution review blocker, finish target-specific notices and license compatibility review.
2. Export a reviewed current snapshot; inspect for secrets/private materials and initialize new history.
3. Configure Actions permissions, signing credentials and main-branch checks in the new repository. Permit the publication token to write the channel file, or supply an appropriately scoped release mechanism compatible with branch protection.
4. Enable GitHub private vulnerability reporting; verify the SECURITY.md route works. Configure Issues and contribution settings; Discussions are optional and disabled in build links by default.
5. Run the official profile in the intended repository, inspect signed/notarized assets and feed URLs, and verify an installed application upgrade. Native Windows/Linux/Intel upgrade acceptance and old-version data migration remain separate checks.
6. Publish only after owner acceptance. Do not delete the existing public repository as a prerequisite for preparing this code.
