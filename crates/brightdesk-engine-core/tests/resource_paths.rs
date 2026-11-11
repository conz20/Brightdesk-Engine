use brightdesk_engine_core::validate_relative_resource_path;

#[test]
fn accepts_safe_relative_resource_paths() {
    for path in [
        "dictionary/en-AU/index.json",
        ".well-known/metadata.json",
        "assets/日本語/words.txt",
    ] {
        assert!(
            validate_relative_resource_path(path).is_ok(),
            "expected safe path to pass: {path}"
        );
    }
}

#[test]
fn rejects_absolute_traversal_and_ambiguous_paths() {
    for path in [
        "",
        "/etc/passwd",
        "../outside.txt",
        "assets/../outside.txt",
        "assets//index.json",
        r"assets\index.json",
        "C:/Windows/system.ini",
        "C:drive-relative.txt",
        "asset:name.txt",
        "asset?name.txt",
        "asset|name.txt",
        "asset\nname.txt",
    ] {
        assert!(
            validate_relative_resource_path(path).is_err(),
            "expected unsafe path to be rejected: {path:?}"
        );
    }
}

#[test]
fn rejects_windows_device_names_on_every_platform() {
    for path in [
        "CON",
        "nul.txt",
        "folder/AUX.json",
        "COM1.dat",
        "lpt9.log",
        "CONIN$",
        "CONOUT$.txt",
        "COM¹",
        "COM².txt",
        "COM³.log",
        "LPT¹",
        "LPT².txt",
        "LPT³.log",
    ] {
        assert!(
            validate_relative_resource_path(path).is_err(),
            "expected reserved Windows path to be rejected: {path}"
        );
    }
}

#[test]
fn rejects_overlong_paths_and_segments() {
    let overlong_segment = "a".repeat(256);
    let overlong_path = format!("{}{}", "a".repeat(1020), "/file");

    assert!(validate_relative_resource_path(&overlong_segment).is_err());
    assert!(validate_relative_resource_path(&overlong_path).is_err());
    assert!(validate_relative_resource_path("trailing-dot.").is_err());
    assert!(validate_relative_resource_path("trailing-space ").is_err());
}
