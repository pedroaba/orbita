//! Settings sections and their navigation labels.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    #[default]
    General,
    Shortcuts,
    Updates,
    ClipX,
}
impl SettingsSection {
    pub(crate) const ALL: [Self; 4] = [Self::General, Self::Shortcuts, Self::Updates, Self::ClipX];
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::General => "Geral",
            Self::Shortcuts => "Atalhos",
            Self::Updates => "Atualizações",
            Self::ClipX => "ClipX",
        }
    }
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::General => "settings.svg",
            Self::Shortcuts => "keyboard.svg",
            Self::Updates => "arrow_sync.svg",
            Self::ClipX => "clipboard.svg",
        }
    }
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::General => "Aparência e inicialização do Órbita.",
            Self::Shortcuts => "Configure os atalhos de captura do Órbita.",
            Self::Updates => "Versões do Órbita e dos apps integrados.",
            Self::ClipX => "Personalize o histórico, a pesquisa e a prévia do ClipX.",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ClipXSection {
    #[default]
    List,
    Window,
    Shortcuts,
    Data,
}
impl ClipXSection {
    pub(super) const ALL: [Self; 4] = [Self::List, Self::Window, Self::Shortcuts, Self::Data];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::List => "Lista e prévia",
            Self::Window => "Janela",
            Self::Shortcuts => "Atalhos",
            Self::Data => "Dados",
        }
    }
}
