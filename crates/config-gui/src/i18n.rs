//! Localization loader - Fluent assets embedded from the
//! workspace-root `i18n/` directory.

smearor_commons_i18n::l10n_catalog! {
    ("en", include_str!("../../../i18n/en/wallpaper-engine-config.ftl")),
    ("de", include_str!("../../../i18n/de/wallpaper-engine-config.ftl")),
}
