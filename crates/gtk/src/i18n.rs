//! Localization loader - Fluent assets embedded from the
//! workspace-root `i18n/` directory.

smearor_commons_i18n::l10n_catalog! {
    ("en", include_str!("../../../i18n/en/wallpaper-engine-gtk.ftl")),
    ("de", include_str!("../../../i18n/de/wallpaper-engine-gtk.ftl")),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labels::Labels;
    use smearor_commons_i18n::fl;

    #[test]
    fn window_title_resolves() {
        assert_eq!(fl!(l10n(), Labels::WindowTitle), "Wallpaper Engine");
    }
}
