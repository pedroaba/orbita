use super::*;

fn settings() -> SettingsState {
    SettingsState {
        applications: std::array::from_fn(|_| ApplicationState { enabled: true }),
        application_error: None,
        section: SettingsSection::General,
        clipx_section: ClipXSection::default(),
        recording_shortcut: None,
        recording_spix: None,
        spix_pending: [None, None],
        preferences: Preferences::default(),
        theme_preference: ThemePreference::Light,
        message: None,
        message_error: false,
        login_startup_status: None,
        login_startup_error: false,
    }
}

#[test]
fn preferences_change_as_soon_as_persistence_succeeds() {
    let mut settings = settings();
    let next = Preferences {
        compact_list: true,
        keep_search: false,
        ..Default::default()
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("preferences.json");
    assert!(settings.persist_preferences(next.clone(), |preferences| {
        std::fs::write(&path, serde_json::to_vec(preferences).unwrap())
            .map_err(|error| error.to_string())
    }));
    assert_eq!(settings.preferences, next);
    let saved: Preferences = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(saved, next);
    assert!(!settings.message_error);
}

#[test]
fn failed_persistence_keeps_the_previous_values_and_navigation() {
    let mut settings = settings();
    settings.section = SettingsSection::ClipX;
    settings.clipx_section = ClipXSection::Window;
    let next = Preferences {
        hide_on_blur: false,
        ..Default::default()
    };
    assert!(!settings.persist_preferences(next, |_| Err("Falha ao salvar.".into())));
    assert_eq!(settings.preferences, Preferences::default());
    assert_eq!(settings.section, SettingsSection::ClipX);
    assert_eq!(settings.clipx_section, ClipXSection::Window);
    assert_eq!(settings.message.as_deref(), Some("Falha ao salvar."));
    assert!(settings.message_error);
}

#[test]
fn a_later_success_clears_the_error_without_replaying_the_failed_change() {
    let mut settings = settings();
    let failed = Preferences {
        content_lines: 3,
        ..Default::default()
    };
    assert!(!settings.persist_preferences(failed, |_| Err("Falha ao salvar.".into())));
    let next = Preferences {
        show_preview: false,
        ..settings.preferences.clone()
    };
    assert!(settings.persist_preferences(next, |_| Ok(())));
    assert_eq!(settings.preferences.content_lines, 2);
    assert!(!settings.preferences.show_preview);
    assert!(settings.message.is_none());
    assert!(!settings.message_error);
}
