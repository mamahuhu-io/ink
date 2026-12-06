use super::*;

const THEME: &str = r##"{"schemaVersion":1,"id":"paper","name":"Paper","variants":{"light":{"colors":{"surface-editor":"#faf8f3"}}}}"##;

#[test]
fn import_and_select_survive_reload() {
    let dir = tempfile::tempdir().unwrap();
    save_theme_at(dir.path(), "paper", THEME).unwrap();
    select_theme_at(dir.path(), "paper").unwrap();
    let result = library_at(dir.path()).unwrap();
    assert_eq!(result.selected, "paper");
    assert_eq!(result.documents, vec![THEME]);
}

#[test]
fn refuses_overwrite_and_path_traversal() {
    let dir = tempfile::tempdir().unwrap();
    save_theme_at(dir.path(), "paper", THEME).unwrap();
    assert!(save_theme_at(dir.path(), "paper", THEME).is_err());
    assert!(save_theme_at(dir.path(), "../outside", THEME).is_err());
    assert!(select_theme_at(dir.path(), "../outside").is_err());
    assert!(save_theme_at(dir.path(), "default", THEME).is_err());
    assert!(save_theme_at(dir.path(), "different-id", THEME).is_err());
}

#[test]
fn missing_selection_and_bad_files_are_recoverable() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("selected.txt"), "missing").unwrap();
    fs::write(dir.path().join("broken.json"), "not-json").unwrap();
    let result = library_at(dir.path()).unwrap();
    assert_eq!(result.selected, "missing");
    assert_eq!(result.rejected, 1);
    assert!(result.documents.is_empty());
    select_theme_at(dir.path(), "default").unwrap();
    assert_eq!(library_at(dir.path()).unwrap().selected, "default");
}

#[test]
fn oversized_or_invalid_imports_do_not_create_files() {
    let dir = tempfile::tempdir().unwrap();
    assert!(save_theme_at(dir.path(), "paper", &" ".repeat(MAX_THEME_BYTES + 1)).is_err());
    assert!(save_theme_at(dir.path(), "paper", "{}").is_err());
    assert!(!dir.path().join("paper.json").exists());
    assert!(select_theme_at(dir.path(), "missing").is_err());
}

#[cfg(unix)]
#[test]
fn library_does_not_follow_symlink_files() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    fs::write(outside.path(), THEME).unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("paper.json")).unwrap();
    assert!(library_at(dir.path()).unwrap().documents.is_empty());
    assert!(select_theme_at(dir.path(), "paper").is_err());
}

#[test]
fn import_checks_extension_size_encoding_and_file_kind() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("paper.JSON");
    fs::write(&path, THEME).unwrap();
    assert_eq!(
        read_theme_import(path.to_string_lossy().into_owned()).unwrap(),
        THEME
    );
    let missing = dir.path().join("missing.json");
    assert_eq!(
        read_theme_import(missing.to_string_lossy().into_owned())
            .err()
            .as_deref(),
        Some("theme_read_failed")
    );
    assert_eq!(
        read_theme_import(dir.path().join("paper.css").to_string_lossy().into_owned())
            .err()
            .as_deref(),
        Some("invalid_theme_file")
    );
    fs::write(&path, vec![b'x'; MAX_THEME_BYTES + 1]).unwrap();
    assert_eq!(
        read_theme_import(path.to_string_lossy().into_owned())
            .err()
            .as_deref(),
        Some("invalid_theme_file")
    );
    fs::write(&path, [255, 254]).unwrap();
    assert_eq!(
        read_theme_import(path.to_string_lossy().into_owned())
            .err()
            .as_deref(),
        Some("theme_read_failed")
    );
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        read_theme_import(path.to_string_lossy().into_owned())
            .err()
            .as_deref(),
        Some("invalid_theme_file")
    );
}

#[test]
fn incomplete_package_is_reported_without_hiding_other_themes() {
    let dir = tempfile::tempdir().unwrap();
    save_theme_at(dir.path(), "paper", THEME).unwrap();
    fs::create_dir(dir.path().join("incomplete")).unwrap();
    fs::create_dir(dir.path().join("Invalid-ID")).unwrap();
    let result = library_at(dir.path()).unwrap();
    assert_eq!(result.selected, "default");
    assert_eq!(result.documents, vec![THEME]);
    assert_eq!(result.rejected, 1);
}

#[test]
fn nonexistent_library_is_empty_and_invalid_schema_is_not_persisted() {
    let dir = tempfile::tempdir().unwrap();
    let result = library_at(&dir.path().join("absent")).unwrap();
    assert_eq!(result.selected, "default");
    assert!(result.documents.is_empty());
    assert_eq!(result.rejected, 0);
    let wrong_schema = THEME.replace("schemaVersion\":1", "schemaVersion\":2");
    assert_eq!(
        save_theme_at(dir.path(), "paper", &wrong_schema)
            .err()
            .as_deref(),
        Some("invalid_theme")
    );
    assert!(!dir.path().join("paper.json").exists());
}
