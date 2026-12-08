use super::*;

fn settings() -> SettingsState {
    let saved = Preferences::default();
    SettingsState {
        applications: std::array::from_fn(|_| ApplicationState { enabled: true }),
        application_error: None,
        section: SettingsSection::General,
        clipx_section: ClipXSection::default(),
        draft: saved.clone(),
        saved,
        draft_theme: ThemePreference::Light,
        saved_theme: ThemePreference::Light,
        message: None,
        message_error: false,
        login_startup_status: None,
        login_startup_error: false,
    }
}

#[test]
fn theme_changes_are_pending_even_without_clipx_changes() {
    let mut settings = settings();
    assert!(!settings.dirty());
    settings.draft_theme = ThemePreference::Dark;
    assert!(settings.dirty());
    settings.discard();
    assert_eq!(settings.draft_theme, ThemePreference::Light);
    assert!(!settings.dirty());
}

#[test]
fn changing_sections_keeps_the_shared_draft_until_discard() {
    let mut settings = settings();
    settings.draft.compact_list = true;
    settings.section = SettingsSection::Updates;
    settings.draft.keep_search = false;
    settings.section = SettingsSection::ClipX;
    settings.clipx_section = ClipXSection::Window;
    assert!(settings.draft.compact_list);
    assert!(!settings.draft.keep_search);
    assert!(settings.dirty());
    settings.discard();
    assert_eq!(settings.draft, Preferences::default());
    assert_eq!(settings.section, SettingsSection::ClipX);
    assert_eq!(settings.clipx_section, ClipXSection::Window);
    assert!(!settings.dirty());
}

#[test]
fn discard_clears_an_apply_error_without_altering_saved_preferences() {
    let mut settings = settings();
    settings.saved.content_lines = 3;
    settings.draft = settings.saved.clone();
    settings.draft.content_lines = 1;
    settings.message = Some("Não foi possível salvar as preferências.".into());
    settings.message_error = true;
    settings.discard();
    assert_eq!(settings.saved.content_lines, 3);
    assert_eq!(settings.draft.content_lines, 3);
    assert!(settings.message.is_none());
    assert!(!settings.dirty());
}
