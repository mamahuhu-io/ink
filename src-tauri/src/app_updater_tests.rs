use super::{
    latest_alpha_release_metadata_url, AppUpdateDownloadEvent, AppUpdateMetadata, GitHubAsset,
    GitHubRelease, ReleaseChannel, ALPHA_METADATA_ASSET_NAME,
};
use serde_json::json;

#[test]
fn release_channel_defaults_to_stable() {
    assert_eq!(
        ReleaseChannel::from_settings_value(None),
        ReleaseChannel::Stable
    );
    assert_eq!(
        ReleaseChannel::from_settings_value(Some("stable")),
        ReleaseChannel::Stable
    );
    assert_eq!(
        ReleaseChannel::from_settings_value(Some("beta")),
        ReleaseChannel::Stable
    );
    assert_eq!(
        ReleaseChannel::from_settings_value(Some("invalid")),
        ReleaseChannel::Stable
    );
}

#[test]
fn release_channel_accepts_alpha() {
    assert_eq!(
        ReleaseChannel::from_settings_value(Some("alpha")),
        ReleaseChannel::Alpha
    );
    assert_eq!(
        ReleaseChannel::from_settings_value(Some("  alpha  ")),
        ReleaseChannel::Alpha
    );
}

#[test]
fn alpha_metadata_never_uses_the_legacy_asset_name() {
    let mut release = github_alpha_release(
        "v2.0.0-alpha.1",
        "2026-12-06T00:00:00Z",
        "https://example.test/legacy-alpha-latest.json",
    );
    release.assets[0].name = "alpha-latest.json".into();
    assert!(latest_alpha_release_metadata_url(&[release]).is_none());
}

#[test]
fn release_channel_endpoints_match_expected_paths() {
    assert_eq!(
        ReleaseChannel::Alpha
            .updater_endpoint_at("https://example.test/ink/")
            .unwrap()
            .as_str(),
        "https://example.test/ink/alpha/latest.json"
    );
    assert_eq!(
        ReleaseChannel::Stable
            .updater_endpoint_at("https://example.test/ink")
            .unwrap()
            .as_str(),
        "https://example.test/ink/stable/latest.json"
    );
}

#[test]
fn alpha_metadata_uses_highest_semantic_version_not_publication_order() {
    let releases = vec![
        github_alpha_release(
            "v2.1.0-alpha.2",
            "2026-12-06T07:00:00Z",
            "https://example.test/newest-version.json",
        ),
        github_alpha_release(
            "v2.1.0-alpha.1",
            "2026-12-06T09:00:00Z",
            "https://example.test/late-retry.json",
        ),
        github_alpha_release(
            "v2.0.9-alpha.99",
            "2026-12-06T10:00:00Z",
            "https://example.test/older-version.json",
        ),
    ];
    assert_eq!(
        latest_alpha_release_metadata_url(&releases)
            .unwrap()
            .as_str(),
        "https://example.test/newest-version.json"
    );
}

#[test]
fn alpha_metadata_rejects_legacy_and_malformed_versions() {
    for tag in [
        "alpha-v2026.12.6-alpha.1",
        "v1.0.4-alpha.1",
        "v02.0.0-alpha.1",
        "v2.0.0-alpha.0",
        "v2.0.0-alpha.01",
        "v2.0.0-beta.1",
        "v2.0.0",
        "v2.0.0-alpha.1+build",
    ] {
        let release = github_alpha_release(
            tag,
            "2026-12-06T07:00:00Z",
            "https://example.test/rejected.json",
        );
        assert!(
            latest_alpha_release_metadata_url(&[release]).is_none(),
            "accepted {tag}"
        );
    }
}

#[test]
fn alpha_release_metadata_url_ignores_drafts_and_non_alpha_assets() {
    let releases = vec![
        GitHubRelease {
            tag_name: "v2.0.0-alpha.18".into(),
            draft: true,
            published_at: "2026-05-08T18:00:00Z".parse().unwrap(),
            assets: vec![GitHubAsset {
                name: "alpha-latest.json".into(),
                browser_download_url: "https://example.com/draft.json".into(),
            }],
        },
        GitHubRelease {
            tag_name: "v2.0.0".into(),
            draft: false,
            published_at: "2026-05-08T19:00:00Z".parse().unwrap(),
            assets: vec![GitHubAsset {
                name: "stable-latest.json".into(),
                browser_download_url: "https://example.com/stable.json".into(),
            }],
        },
        github_alpha_release(
            "v2.0.0-alpha.17",
            "2026-05-08T17:00:00Z",
            "https://example.com/alpha-latest.json",
        ),
    ];

    assert_eq!(
        latest_alpha_release_metadata_url(&releases)
            .unwrap()
            .as_str(),
        "https://example.com/alpha-latest.json"
    );
}

#[test]
fn update_metadata_serializes_for_frontend_consumers() {
    let metadata = AppUpdateMetadata {
        current_version: "2.0.0".into(),
        version: "2.0.1".into(),
        date: Some("2026-04-30T12:00:00Z".into()),
        body: Some("Bug fixes".into()),
    };

    assert_eq!(
        serde_json::to_value(metadata).unwrap(),
        json!({
            "currentVersion": "2.0.0",
            "version": "2.0.1",
            "date": "2026-04-30T12:00:00Z",
            "body": "Bug fixes"
        })
    );
}

#[test]
fn download_events_serialize_as_tagged_frontend_events() {
    let events = [
        (
            AppUpdateDownloadEvent::Started {
                content_length: Some(4096),
            },
            json!({
                "event": "Started",
                "data": { "contentLength": 4096 }
            }),
        ),
        (
            AppUpdateDownloadEvent::Progress { chunk_length: 512 },
            json!({
                "event": "Progress",
                "data": { "chunkLength": 512 }
            }),
        ),
        (
            AppUpdateDownloadEvent::Finished,
            json!({ "event": "Finished" }),
        ),
    ];

    for (event, expected) in events {
        assert_eq!(serde_json::to_value(event).unwrap(), expected);
    }
}

fn github_alpha_release(
    tag_name: &str,
    published_at: &str,
    browser_download_url: &str,
) -> GitHubRelease {
    GitHubRelease {
        tag_name: tag_name.into(),
        draft: false,
        published_at: published_at.parse().unwrap(),
        assets: vec![GitHubAsset {
            name: ALPHA_METADATA_ASSET_NAME.into(),
            browser_download_url: browser_download_url.into(),
        }],
    }
}
