use super::{Attachment, image_mime};
use std::path::PathBuf;

// CLAUDE-16, CLAUDE-18: an attachment is an image by its file name, whatever the case; any other is a file.
#[test]
fn an_image_is_known_by_its_file_name() {
    assert_eq!(image_mime(&PathBuf::from("a.PNG")), Some("image/png"));
    assert_eq!(image_mime(&PathBuf::from("a.jpeg")), Some("image/jpeg"));
    assert_eq!(image_mime(&PathBuf::from("a.md")), None);
    assert!(matches!(
        Attachment::of("x/a.webp".into()),
        Attachment::Image(_)
    ));
    assert!(matches!(
        Attachment::of("x/a.md".into()),
        Attachment::File(_)
    ));
    assert_eq!(
        Attachment::of("x/a.md".into()).path(),
        PathBuf::from("x/a.md")
    );
}
