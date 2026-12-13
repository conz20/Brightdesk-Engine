use brightdesk_engine_core::media_file_type::FileExtension;

#[test]
fn maps_artcraft_media_types_for_images_audio_video_and_3d() {
    assert_eq!(
        FileExtension::from_mime_type("image/jpeg"),
        Some(FileExtension::Jpg)
    );
    assert_eq!(
        FileExtension::from_mime_type("audio/flac"),
        Some(FileExtension::Flac)
    );
    assert_eq!(
        FileExtension::from_mime_type("video/quicktime"),
        Some(FileExtension::Mov)
    );
    assert_eq!(
        FileExtension::from_mime_type("model/gltf-binary"),
        Some(FileExtension::Glb)
    );
    assert_eq!(
        FileExtension::from_mime_type("model/obj"),
        Some(FileExtension::Obj)
    );
}

#[test]
fn maps_common_brightdesk_office_documents() {
    assert_eq!(
        FileExtension::from_mime_type(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        ),
        Some(FileExtension::Docx)
    );
    assert_eq!(
        FileExtension::from_mime_type(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        ),
        Some(FileExtension::Xlsx)
    );
    assert_eq!(
        FileExtension::from_mime_type(
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        ),
        Some(FileExtension::Pptx)
    );
    assert_eq!(
        FileExtension::from_mime_type("application/vnd.oasis.opendocument.text"),
        Some(FileExtension::Odt)
    );
    assert_eq!(
        FileExtension::from_mime_type("application/pdf"),
        Some(FileExtension::Pdf)
    );
    assert_eq!(
        FileExtension::from_mime_type("text/csv"),
        Some(FileExtension::Csv)
    );
}

#[test]
fn normalizes_ascii_case_whitespace_and_mime_parameters() {
    assert_eq!(
        FileExtension::from_mime_type("  TEXT/CSV ; charset=utf-8 "),
        Some(FileExtension::Csv)
    );
}

#[test]
fn returns_canonical_mime_and_extension_values() {
    let extension = FileExtension::from_mime_type("image/jpeg").unwrap();
    assert_eq!(extension.mime_type(), "image/jpeg");
    assert_eq!(extension.extension_with_period(), ".jpg");
    assert_eq!(extension.extension_without_period(), "jpg");
}

#[test]
fn rejects_unknown_and_empty_mime_values() {
    assert_eq!(FileExtension::from_mime_type("application/x-unknown"), None);
    assert_eq!(FileExtension::from_mime_type(""), None);
    assert_eq!(FileExtension::from_mime_type("; charset=utf-8"), None);
}
