//! Settings sections and their navigation labels.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    #[default]
    General,
    Spix,
    Updates,
    ClipX,
}
impl SettingsSection {
    pub(crate) const ALL: [Self; 4] = [Self::General, Self::Updates, Self::Spix, Self::ClipX];
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::General => "Geral",
            Self::Spix => "Spix",
            Self::Updates => "Atualizações",
            Self::ClipX => "ClipX",
        }
    }
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::General => "settings.svg",
            Self::Spix => "screenshot.svg",
            Self::Updates => "arrow_sync.svg",
            Self::ClipX => "clipboard.svg",
        }
    }
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::General => "Aparência e inicialização do Órbita.",
            Self::Spix => "Configure as capturas e os atalhos do Spix.",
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
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::List => "Organize os resultados do histórico e a leitura do conteúdo.",
            Self::Window => "Escolha como a pesquisa abre e se comporta ao trocar de aplicativo.",
            Self::Shortcuts => "Personalize as combinações para abrir e usar o ClipX.",
            Self::Data => "Consulte o histórico local e os arquivos armazenados pelo ClipX.",
        }
    }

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
