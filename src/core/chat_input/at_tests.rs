use super::{PathBuf, template_files};

// CLAUDE-25: templates are the files that project-structure.toml names, and those of `templates` folders.
#[test]
fn templates_are_named_ones_and_those_of_templates_folders() {
    let files: Vec<PathBuf> = [
        "docs/templates/adr.md",
        "docs/guides/templates/spec.md",
        "docs/specs/a.md",
        "templates.md",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    let named = vec![
        PathBuf::from("docs/forms/spec.md"),
        PathBuf::from("docs/templates/adr.md"),
    ];
    let t = template_files(&named, &files);
    assert_eq!(
        t,
        vec![
            PathBuf::from("docs/forms/spec.md"),
            PathBuf::from("docs/guides/templates/spec.md"),
            PathBuf::from("docs/templates/adr.md")
        ]
    );
}
