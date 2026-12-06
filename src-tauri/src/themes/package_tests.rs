use super::package::*;
use std::collections::BTreeMap;
use std::fs;

fn fixture() -> ThemePackageData {
    ThemePackageData {
        manifest: r##"{"schemaVersion":2,"id":"vue","name":"Vue","variants":{"light":{"colors":{}}},"styles":{"editor":"editor.css"},"fonts":[]}"##.into(),
        assets: BTreeMap::from([("editor.css".into(), "Lmluay1jb250ZW50IHsgY29sb3I6ICMzNDQ5NWU7IH0=".into())]),
    }
}

#[test]
fn installs_updates_and_keeps_previous_package() {
    let dir = tempfile::tempdir().unwrap();
    let data = fixture();
    install_at(dir.path(), &data, false).unwrap();
    assert_eq!(load_at(dir.path(), "vue").unwrap().manifest, data.manifest);
    assert!(install_at(dir.path(), &data, false).is_err());
    install_at(dir.path(), &data, true).unwrap();
    assert!(dir.path().join(".vue.backup/theme.json").is_file());
}

#[test]
fn missing_resources_do_not_replace_current_theme() {
    let dir = tempfile::tempdir().unwrap();
    let data = fixture();
    install_at(dir.path(), &data, false).unwrap();
    let mut broken = data.clone();
    broken.assets.clear();
    assert!(install_at(dir.path(), &broken, true).is_err());
    assert_eq!(load_at(dir.path(), "vue").unwrap().assets, data.assets);
}

#[test]
fn rejects_undeclared_resources_and_traversal() {
    let dir = tempfile::tempdir().unwrap();
    let mut data = fixture();
    data.assets.insert("../outside.css".into(), "".into());
    assert!(install_at(dir.path(), &data, false).is_err());
    assert!(load_at(dir.path(), "../outside").is_err());
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_assets() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("theme.json"), fixture().manifest).unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("editor.css")).unwrap();
    assert!(read_directory(dir.path()).is_err());
}

#[test]
fn nested_styles_and_fonts_round_trip_through_the_import_command() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let dir = tempfile::tempdir().unwrap();
    let mut data = fixture();
    let mut manifest: serde_json::Value = serde_json::from_str(&data.manifest).unwrap();
    manifest["styles"] =
        serde_json::json!({"light": "styles/light.css", "dark": "styles/dark.css"});
    manifest["fonts"] = serde_json::json!([{"src": "fonts/example.woff2"}]);
    data.manifest = manifest.to_string();
    data.assets = BTreeMap::from([
        (
            "styles/light.css".into(),
            STANDARD.encode(b".ink-content { color: black; }"),
        ),
        (
            "styles/dark.css".into(),
            STANDARD.encode(b".ink-content { color: white; }"),
        ),
        (
            "fonts/example.woff2".into(),
            STANDARD.encode([0, 1, 2, 255]),
        ),
    ]);
    install_at(dir.path(), &data, false).unwrap();
    let imported = super::package_commands::read_theme_package(
        dir.path().join("vue").to_string_lossy().into_owned(),
    )
    .unwrap();
    assert_eq!(imported.manifest, data.manifest);
    assert_eq!(imported.assets, data.assets);
    assert_eq!(
        fs::read(dir.path().join("vue/fonts/example.woff2")).unwrap(),
        [0, 1, 2, 255]
    );
}

#[test]
fn rejects_invalid_manifests_without_creating_installation_files() {
    let dir = tempfile::tempdir().unwrap();
    for (manifest, expected) in [
        ("not-json", "invalid_theme"),
        (r#"{"schemaVersion":2,"fonts":[]}"#, "invalid_theme_id"),
        (
            r#"{"schemaVersion":1,"id":"vue","fonts":[]}"#,
            "invalid_theme_package",
        ),
        (
            r#"{"schemaVersion":2,"id":"default","fonts":[]}"#,
            "invalid_theme_package",
        ),
        (
            r#"{"schemaVersion":2,"id":"vue","fonts":{}}"#,
            "invalid_theme_fonts",
        ),
        (
            r#"{"schemaVersion":2,"id":"vue","fonts":[],"styles":[]}"#,
            "invalid_theme_styles",
        ),
    ] {
        let data = ThemePackageData {
            manifest: manifest.into(),
            assets: BTreeMap::new(),
        };
        assert_eq!(
            install_at(dir.path(), &data, false).err().as_deref(),
            Some(expected)
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
    let data = ThemePackageData {
        manifest: " ".repeat(131_073),
        assets: BTreeMap::new(),
    };
    assert_eq!(
        install_at(dir.path(), &data, false).err().as_deref(),
        Some("theme_too_large")
    );
}

#[test]
fn rejects_invalid_resource_paths_types_and_font_counts_before_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let original = fixture();
    install_at(dir.path(), &original, false).unwrap();
    for (field, value, expected) in [
        (
            "styles",
            serde_json::json!({"editor": "../outside.css"}),
            "invalid_theme_resource_path",
        ),
        (
            "styles",
            serde_json::json!({"editor": "/outside.css"}),
            "invalid_theme_resource_path",
        ),
        (
            "styles",
            serde_json::json!({"editor": "script.js"}),
            "invalid_theme_resource_type",
        ),
        (
            "styles",
            serde_json::json!({"unknown": "editor.css"}),
            "invalid_theme_styles",
        ),
        (
            "styles",
            serde_json::json!({"editor": 42}),
            "invalid_theme_resource",
        ),
        (
            "fonts",
            serde_json::json!([{"src": "font.exe"}]),
            "invalid_theme_resource_type",
        ),
        (
            "fonts",
            serde_json::json!(vec![serde_json::json!({"src":"font.woff2"}); 33]),
            "too_many_fonts",
        ),
    ] {
        let mut data = original.clone();
        let mut manifest: serde_json::Value = serde_json::from_str(&data.manifest).unwrap();
        manifest[field] = value;
        data.manifest = manifest.to_string();
        assert_eq!(
            install_at(dir.path(), &data, true).err().as_deref(),
            Some(expected)
        );
        assert_eq!(load_at(dir.path(), "vue").unwrap().assets, original.assets);
        assert!(!dir.path().join(".vue.backup").exists());
    }
}

#[test]
fn rejects_corrupt_or_oversized_assets_without_touching_the_installed_theme() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let dir = tempfile::tempdir().unwrap();
    let original = fixture();
    install_at(dir.path(), &original, false).unwrap();
    for (encoded, expected) in [
        ("not base64!".to_string(), "invalid_theme_asset"),
        (
            STANDARD.encode(vec![b'x'; 131_073]),
            "theme_asset_too_large",
        ),
        ("x".repeat(200_000), "theme_asset_too_large"),
    ] {
        let mut data = original.clone();
        data.assets.insert("editor.css".into(), encoded);
        assert_eq!(
            install_at(dir.path(), &data, true).err().as_deref(),
            Some(expected)
        );
        assert_eq!(load_at(dir.path(), "vue").unwrap().assets, original.assets);
    }
    let mut missing = original.clone();
    missing.assets = BTreeMap::from([("different.css".into(), "".into())]);
    assert_eq!(
        install_at(dir.path(), &missing, true).err().as_deref(),
        Some("theme_asset_missing")
    );
}

#[test]
fn successive_updates_keep_the_previous_version_recoverable() {
    let dir = tempfile::tempdir().unwrap();
    let mut data = fixture();
    for name in ["First", "Second", "Third"] {
        let mut manifest: serde_json::Value = serde_json::from_str(&data.manifest).unwrap();
        manifest["name"] = name.into();
        data.manifest = manifest.to_string();
        install_at(dir.path(), &data, name != "First").unwrap();
    }
    assert!(load_at(dir.path(), "vue")
        .unwrap()
        .manifest
        .contains("Third"));
    fs::remove_dir_all(dir.path().join("vue")).unwrap();
    assert!(load_at(dir.path(), "vue")
        .unwrap()
        .manifest
        .contains("Second"));
    let library = super::library_at(dir.path()).unwrap();
    assert_eq!(library.documents.len(), 1);
    assert!(library.documents[0].contains("Second"));
    assert_eq!(library.rejected, 0);
}

#[test]
fn missing_or_mismatched_import_directories_fail_without_overwriting_legacy_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing");
    assert_eq!(
        read_directory(&path).err().as_deref(),
        Some("theme_directory_missing")
    );
    fs::write(&path, "existing file").unwrap();
    assert_eq!(
        read_directory(&path).err().as_deref(),
        Some("invalid_theme_directory")
    );
    fs::write(dir.path().join("vue.json"), "legacy content").unwrap();
    assert_eq!(
        install_at(dir.path(), &fixture(), false).err().as_deref(),
        Some("duplicate_legacy_theme")
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("vue.json")).unwrap(),
        "legacy content"
    );
    fs::remove_file(dir.path().join("vue.json")).unwrap();
    install_at(dir.path(), &fixture(), false).unwrap();
    fs::rename(dir.path().join("vue"), dir.path().join("renamed")).unwrap();
    assert_eq!(
        load_at(dir.path(), "renamed").err().as_deref(),
        Some("theme_id_mismatch")
    );
}
