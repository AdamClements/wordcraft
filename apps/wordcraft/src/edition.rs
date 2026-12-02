//! The edition this program was built as. `WORDCRAFT_EDITION=classic` at build time makes
//! WordCraft Classic: the classic window (menus and toolbars), semantic editing and the
//! manuscript defaults from the first launch, under its own name and its own settings folder, so
//! it installs beside the standard app without sharing its preferences.

/// Whether this is the classic edition.
pub fn classic() -> bool {
    option_env!("WORDCRAFT_EDITION") == Some("classic")
}

/// The classic edition's settings folder: the standard one's, renamed (`WordCraft Classic` on
/// macOS and Windows, `wordcraft-classic` elsewhere).
pub fn classic_settings_dir(standard: &std::path::Path) -> std::path::PathBuf {
    let name = standard.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "wordcraft".into());
    let renamed = if name.chars().any(char::is_uppercase) { format!("{name} Classic") } else { format!("{name}-classic") };
    standard.with_file_name(renamed)
}

#[cfg(test)]
mod tests {
    use super::classic_settings_dir;
    use std::path::Path;

    #[test]
    fn the_classic_settings_folder_is_beside_the_standard_one_and_not_it() {
        for standard in ["/Users/a/Library/Application Support/WordCraft", "/home/a/.config/wordcraft"] {
            let classic = classic_settings_dir(Path::new(standard));
            assert_ne!(classic, Path::new(standard));
            assert_eq!(classic.parent(), Path::new(standard).parent());
        }
    }
}
