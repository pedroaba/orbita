use std::rc::Rc;

use gpui_kit::{
    App, Div, Window,
    component::{Disableable, Selectable, button::ButtonVariants},
    prelude::*,
    px,
};

use super::SettingsState;
use crate::{
    components::{TextRole, badge, button, column, divider, row, switch, text},
    login_startup::{self, LoginStatus},
    preferences::Preferences,
    state::{ThemePreference, use_theme},
    theme::{CARD_RADIUS, RgbExt, spacing},
};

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
    fn description(self) -> &'static str {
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
    const ALL: [Self; 4] = [Self::List, Self::Window, Self::Shortcuts, Self::Data];
    fn label(self) -> &'static str {
        match self {
            Self::List => "Lista e prévia",
            Self::Window => "Janela",
            Self::Shortcuts => "Atalhos",
            Self::Data => "Dados",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum PreferenceToggle {
    Compact,
    Preview,
    Metadata,
    Syntax,
    HideOnBlur,
    KeepSearch,
}
#[derive(Clone, Copy)]
pub(crate) enum SettingsAction {
    Section(SettingsSection),
    ClipXSection(ClipXSection),
    Theme(ThemePreference),
    Toggle(PreferenceToggle, bool),
    Lines(u8),
    FontSize(u8),
    LoginStartup(bool),
    Apply,
    Restore,
    Discard,
    CaptureShortcuts,
    Releases,
    DataFolder,
    ClipXFolder,
    Logs,
}
type OnAction = Rc<dyn Fn(SettingsAction, &mut Window, &mut App)>;

impl SettingsState {
    pub(crate) fn handle(&mut self, action: SettingsAction, cx: &mut App) {
        self.message = None;
        self.message_error = false;
        match action {
            SettingsAction::Section(section) => self.section = section,
            SettingsAction::ClipXSection(section) => self.clipx_section = section,
            SettingsAction::Theme(theme) => self.draft_theme = theme,
            SettingsAction::Lines(lines) => self.draft.content_lines = lines,
            SettingsAction::FontSize(size) => self.draft.preview_font_size = size,
            SettingsAction::Toggle(setting, value) => match setting {
                PreferenceToggle::Compact => self.draft.compact_list = value,
                PreferenceToggle::Preview => self.draft.show_preview = value,
                PreferenceToggle::Metadata => self.draft.show_metadata = value,
                PreferenceToggle::Syntax => self.draft.syntax_highlighting = value,
                PreferenceToggle::HideOnBlur => self.draft.hide_on_blur = value,
                PreferenceToggle::KeepSearch => self.draft.keep_search = value,
            },
            SettingsAction::LoginStartup(value) => self.set_login_startup(value),
            SettingsAction::Apply => {
                self.apply(cx);
            }
            SettingsAction::Discard => self.discard(),
            SettingsAction::Restore => {
                let defaults = Preferences::default();
                match self.section {
                    SettingsSection::General => self.draft_theme = ThemePreference::System,
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::List => {
                        self.draft.compact_list = defaults.compact_list;
                        self.draft.show_preview = defaults.show_preview;
                        self.draft.content_lines = defaults.content_lines;
                        self.draft.show_metadata = defaults.show_metadata;
                        self.draft.preview_font_size = defaults.preview_font_size;
                        self.draft.syntax_highlighting = defaults.syntax_highlighting;
                    }
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::Window => {
                        self.draft.hide_on_blur = defaults.hide_on_blur;
                        self.draft.keep_search = defaults.keep_search;
                    }
                    _ => {}
                }
            }
            SettingsAction::CaptureShortcuts => {
                #[cfg(target_os = "macos")]
                if let Err(error) = crate::shortcuts::open_settings(cx) {
                    self.message = Some(format!("Não foi possível abrir os atalhos: {error}"));
                    self.message_error = true;
                }
            }
            SettingsAction::Releases => cx.open_url("https://github.com/pedroaba/orbita/releases"),
            SettingsAction::DataFolder => {
                if let Some(path) = dirs::data_dir().map(|path| path.join("Orbita")) {
                    cx.reveal_path(&path);
                } else {
                    self.message = Some("Diretório de dados indisponível.".into());
                    self.message_error = true;
                }
            }
            SettingsAction::ClipXFolder => {
                let path = std::env::var_os("ORBITA_CLIPBOARD_DB")
                    .map(std::path::PathBuf::from)
                    .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
                    .or_else(|| dirs::data_dir().map(|path| path.join("Orbita").join("clipx")));
                if let Some(path) = path {
                    cx.reveal_path(&path);
                } else {
                    self.message = Some("Diretório do ClipX indisponível.".into());
                    self.message_error = true;
                }
            }
            SettingsAction::Logs => {
                #[cfg(target_os = "macos")]
                crate::telemetry::open(cx);
            }
        }
    }
}

pub(crate) fn settings_screen(
    settings: &SettingsState,
    on_action: impl Fn(SettingsAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = use_theme();
    let on_action: OnAction = Rc::new(on_action);
    let content = match settings.section {
        SettingsSection::General => general(settings, &on_action),
        SettingsSection::ClipX => clipx(settings, &on_action, cx),
        SettingsSection::Shortcuts => shortcuts(&on_action),
        SettingsSection::Updates => updates(&on_action),
    };
    column()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .child(
            column()
                .px(spacing::S10)
                .pt(spacing::S9)
                .pb(spacing::S6)
                .gap(spacing::S2_5)
                .child(text(TextRole::PageTitle, settings.section.label()))
                .child(text(TextRole::PageSubtitle, settings.section.description())),
        )
        .child(
            column()
                .id(("settings-content", settings.section as usize))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(spacing::S10)
                .pb(spacing::S6)
                .gap(spacing::S5)
                .child(content),
        )
        .child(divider())
        .child(
            row()
                .min_h(px(64.))
                .flex_none()
                .items_center()
                .gap(spacing::S3)
                .px(spacing::S10)
                .py(spacing::S3)
                .bg(theme.background.rgb())
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(text(
                            TextRole::Metadata,
                            if settings.dirty() {
                                "Alterações não aplicadas"
                            } else {
                                "Nenhuma alteração pendente"
                            },
                        ))
                        .children(settings.message.as_ref().map(|message| {
                            text(TextRole::SmallLabel, message.clone()).text_color(
                                if settings.message_error {
                                    theme.error
                                } else {
                                    theme.muted_foreground
                                }
                                .rgb(),
                            )
                        })),
                )
                .child(
                    action_button(
                        "restore-settings",
                        "Restaurar seção",
                        SettingsAction::Restore,
                        &on_action,
                    )
                    .secondary()
                    .disabled(
                        !(settings.section == SettingsSection::General
                            || (settings.section == SettingsSection::ClipX
                                && matches!(
                                    settings.clipx_section,
                                    ClipXSection::List | ClipXSection::Window
                                ))),
                    ),
                )
                .child(
                    action_button(
                        "discard-settings",
                        "Descartar",
                        SettingsAction::Discard,
                        &on_action,
                    )
                    .secondary()
                    .disabled(!settings.dirty()),
                )
                .child(
                    action_button(
                        "apply-settings",
                        "Aplicar",
                        SettingsAction::Apply,
                        &on_action,
                    )
                    .primary()
                    .disabled(!settings.dirty()),
                ),
        )
}

fn action_button(
    id: &'static str,
    label: &'static str,
    action: SettingsAction,
    handler: &OnAction,
) -> gpui_kit::component::button::Button {
    let handler = Rc::clone(handler);
    button(id)
        .label(label)
        .on_click(move |_, window, cx| handler(action, window, cx))
}
fn panel() -> Div {
    let theme = use_theme();
    column()
        .rounded(CARD_RADIUS)
        .border_1()
        .border_color(theme.border.rgb())
        .bg(theme.background.rgb())
}
fn preference(
    title: &'static str,
    description: &'static str,
    control: impl IntoElement,
) -> impl IntoElement {
    row()
        .id(title)
        .min_h(px(76.))
        .items_center()
        .gap(spacing::S4)
        .p(spacing::S4)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(text(TextRole::Label, title))
                .child(
                    text(TextRole::Body, description)
                        .text_size(px(12.))
                        .line_height(px(18.)),
                ),
        )
        .child(control)
}
fn toggle(
    id: &'static str,
    label: &'static str,
    value: bool,
    kind: PreferenceToggle,
    handler: &OnAction,
) -> impl IntoElement {
    let handler = Rc::clone(handler);
    switch(id, label, value, true, move |value, window, cx| {
        handler(SettingsAction::Toggle(kind, value), window, cx)
    })
}
fn options(
    id: &'static str,
    values: impl IntoIterator<Item = (&'static str, bool, SettingsAction)>,
    handler: &OnAction,
) -> Div {
    row()
        .gap_1()
        .flex_none()
        .children(
            values
                .into_iter()
                .enumerate()
                .map(|(index, (label, selected, action))| {
                    let handler = Rc::clone(handler);
                    button((id, index))
                        .label(label)
                        .secondary()
                        .when(selected, |button| button.primary())
                        .selected(selected)
                        .on_click(move |_, window, cx| handler(action, window, cx))
                }),
        )
}
fn general(settings: &SettingsState, handler: &OnAction) -> Div {
    let theme_options = options(
        "settings-theme",
        [
            (
                "Claro",
                settings.draft_theme == ThemePreference::Light,
                SettingsAction::Theme(ThemePreference::Light),
            ),
            (
                "Escuro",
                settings.draft_theme == ThemePreference::Dark,
                SettingsAction::Theme(ThemePreference::Dark),
            ),
            (
                "Sistema",
                settings.draft_theme == ThemePreference::System,
                SettingsAction::Theme(ThemePreference::System),
            ),
        ],
        handler,
    );
    column()
        .gap(spacing::S5)
        .child(panel().child(preference(
            "Tema",
            "Define a aparência de todas as janelas do Órbita.",
            theme_options,
        )))
        .when(login_startup::is_supported(), |content| {
            let handler = Rc::clone(handler);
            let description = match settings.login_startup_status {
                None => "Não foi possível ler a configuração de início de sessão.",
                _ if settings.login_startup_error => "Não foi possível salvar. Tente novamente.",
                Some(LoginStatus::RequiresApproval) => {
                    "Autorize em Ajustes do Sistema › Geral › Itens de Início."
                }
                _ => "Abra o Órbita ao entrar no macOS. Esta opção é aplicada imediatamente.",
            };
            content.child(panel().child(preference(
                "Iniciar com o macOS",
                description,
                switch(
                    "settings-startup",
                    "Iniciar com o macOS",
                    matches!(
                        settings.login_startup_status,
                        Some(LoginStatus::Enabled | LoginStatus::RequiresApproval)
                    ),
                    settings.login_startup_status.is_some(),
                    move |value, window, cx| {
                        handler(SettingsAction::LoginStartup(value), window, cx)
                    },
                ),
            )))
        })
        .child(text(
            TextRole::Metadata,
            "Escala da interface e movimento serão adicionados em uma próxima etapa.",
        ))
        .child(
            panel().child(preference(
                "Dados e diagnóstico do Órbita",
                "Acesse os arquivos de configuração e os registros de todos os apps.",
                row()
                    .gap(spacing::S2)
                    .child(action_button(
                        "data-folder",
                        "Abrir pasta de dados",
                        SettingsAction::DataFolder,
                        handler,
                    ))
                    .child(
                        action_button("settings-logs", "Ver logs", SettingsAction::Logs, handler)
                            .disabled(!cfg!(target_os = "macos")),
                    ),
            )),
        )
}
fn clipx(settings: &SettingsState, handler: &OnAction, cx: &App) -> Div {
    let content = match settings.clipx_section {
        ClipXSection::List => list(settings, handler),
        ClipXSection::Window => window(settings, handler),
        ClipXSection::Shortcuts => clipx_shortcuts(),
        ClipXSection::Data => clipx_data(handler, cx),
    };
    column()
        .gap(spacing::S5)
        .child(
            row()
                .gap(spacing::S2)
                .flex_wrap()
                .children(ClipXSection::ALL.into_iter().map(|section| {
                    let handler = Rc::clone(handler);
                    button(("clipx-section", section as usize))
                        .label(section.label())
                        .secondary()
                        .when(settings.clipx_section == section, |button| button.primary())
                        .selected(settings.clipx_section == section)
                        .on_click(move |_, window, cx| {
                            handler(SettingsAction::ClipXSection(section), window, cx)
                        })
                })),
        )
        .child(content)
}

fn list(settings: &SettingsState, handler: &OnAction) -> Div {
    let prefs = &settings.draft;
    panel()
        .child(preference(
            "Densidade da lista",
            "Espaçamento entre os itens do histórico.",
            options(
                "list-density",
                [
                    (
                        "Confortável",
                        !prefs.compact_list,
                        SettingsAction::Toggle(PreferenceToggle::Compact, false),
                    ),
                    (
                        "Compacta",
                        prefs.compact_list,
                        SettingsAction::Toggle(PreferenceToggle::Compact, true),
                    ),
                ],
                handler,
            ),
        ))
        .child(divider())
        .child(preference(
            "Painel de prévia",
            "Mostra o conteúdo do item selecionado.",
            toggle(
                "settings-preview",
                "Painel de prévia",
                prefs.show_preview,
                PreferenceToggle::Preview,
                handler,
            ),
        ))
        .child(divider())
        .child(preference(
            "Linhas de conteúdo por item",
            "Quantidade de linhas exibidas em cada resultado.",
            options(
                "content-lines",
                [
                    (
                        "1 linha",
                        prefs.content_lines == 1,
                        SettingsAction::Lines(1),
                    ),
                    (
                        "2 linhas",
                        prefs.content_lines == 2,
                        SettingsAction::Lines(2),
                    ),
                    (
                        "3 linhas",
                        prefs.content_lines == 3,
                        SettingsAction::Lines(3),
                    ),
                ],
                handler,
            ),
        ))
        .child(divider())
        .child(preference(
            "Metadados na lista",
            "Mostra o tipo e a quantidade de caracteres. A fixação permanece visível.",
            toggle(
                "settings-metadata",
                "Metadados na lista",
                prefs.show_metadata,
                PreferenceToggle::Metadata,
                handler,
            ),
        ))
        .child(divider())
        .child(preference(
            "Tamanho do texto da prévia",
            "Tamanho base do conteúdo no painel de prévia.",
            options(
                "preview-font",
                [
                    (
                        "12",
                        prefs.preview_font_size == 12,
                        SettingsAction::FontSize(12),
                    ),
                    (
                        "14",
                        prefs.preview_font_size == 14,
                        SettingsAction::FontSize(14),
                    ),
                    (
                        "16",
                        prefs.preview_font_size == 16,
                        SettingsAction::FontSize(16),
                    ),
                    (
                        "18",
                        prefs.preview_font_size == 18,
                        SettingsAction::FontSize(18),
                    ),
                ],
                handler,
            ),
        ))
        .child(divider())
        .child(preference(
            "Destaque de sintaxe",
            "Realça código e JSON no painel de prévia.",
            toggle(
                "settings-syntax",
                "Destaque de sintaxe",
                prefs.syntax_highlighting,
                PreferenceToggle::Syntax,
                handler,
            ),
        ))
}
fn window(settings: &SettingsState, handler: &OnAction) -> Div {
    column()
        .gap(spacing::S5)
        .child(
            panel()
                .child(preference(
                    "Ocultar ao perder foco",
                    "Fecha a pesquisa quando outra janela recebe o foco.",
                    toggle(
                        "settings-blur",
                        "Ocultar ao perder foco",
                        settings.draft.hide_on_blur,
                        PreferenceToggle::HideOnBlur,
                        handler,
                    ),
                ))
                .child(divider())
                .child(preference(
                    "Busca ao reabrir",
                    "Limpar também retorna ao filtro Todos.",
                    options(
                        "keep-search",
                        [
                            (
                                "Manter",
                                settings.draft.keep_search,
                                SettingsAction::Toggle(PreferenceToggle::KeepSearch, true),
                            ),
                            (
                                "Limpar",
                                !settings.draft.keep_search,
                                SettingsAction::Toggle(PreferenceToggle::KeepSearch, false),
                            ),
                        ],
                        handler,
                    ),
                )),
        )
        .child(text(
            TextRole::Body,
            "Material da pesquisa, posição e restauração do tamanho da janela do ClipX serão adicionados em uma próxima etapa.",
        ))
}
fn shortcuts(handler: &OnAction) -> Div {
    panel().child(preference(
        "Capturas · Atalhos globais",
        "Configure a captura da tela principal e a seleção de região ou janela.",
        action_button(
            "capture-shortcuts",
            "Configurar…",
            SettingsAction::CaptureShortcuts,
            handler,
        )
        .disabled(!cfg!(target_os = "macos")),
    ))
}
fn clipx_shortcuts() -> Div {
    let rows = [
        ("ClipX · Abrir pesquisa", "Global", "⌘ ⇧ V"),
        ("Copiar e colar", "Na pesquisa", "↵"),
        ("Copiar sem colar", "Na pesquisa", "⌘ ↵"),
        ("Fixar / desafixar", "Na pesquisa", "⌘ P"),
        ("Excluir item", "Na pesquisa", "⌘ D"),
        ("Próximo filtro", "Na pesquisa", "Ctrl Tab"),
        ("Fechar pesquisa", "Na pesquisa", "Esc"),
        ("Item anterior / próximo", "Na pesquisa", "↑ / ↓"),
    ];
    column().gap(spacing::S5)
        .child(panel().children(rows.into_iter().enumerate().map(|(index, (label, scope, shortcut))| {
            row().id(("shortcut-catalog", index)).items_center().min_h(px(42.)).px(spacing::S4).gap(spacing::S3)
                .when(index > 0, |row| row.border_t_1().border_color(use_theme().border.rgb()))
                .child(text(TextRole::SmallLabel, label).flex_1())
                .child(text(TextRole::Metadata, scope))
                .child(badge(shortcut).min_w(px(76.)).justify_center())
        })))
        .child(text(TextRole::Metadata, "Os atalhos do ClipX são fixos nesta versão. A gravação personalizada será adicionada posteriormente."))
}
fn updates(handler: &OnAction) -> Div {
    column()
        .gap(spacing::S5)
        .child(
            panel()
                .child(preference(
                    "Órbita",
                    "Consulte as versões publicadas e suas notas no GitHub.",
                    badge(concat!("Versão ", env!("CARGO_PKG_VERSION"))),
                ))
                .child(divider())
                .child(row().p(spacing::S4).child(action_button(
                    "published-releases",
                    "Abrir versões publicadas",
                    SettingsAction::Releases,
                    handler,
                ))),
        )
        .child(panel().child(preference(
            "Verificação automática",
            "A verificação e a instalação de atualizações ainda não estão disponíveis.",
            badge("Em implementação"),
        )))
}
fn clipx_data(handler: &OnAction, cx: &App) -> Div {
    #[cfg(target_os = "macos")]
    let count = cx
        .try_global::<crate::clipboard::ClipboardHistory>()
        .map(|history| {
            if history.error.is_some() {
                "Histórico indisponível".to_owned()
            } else if history.loading {
                "Carregando histórico…".to_owned()
            } else {
                format!("{} itens no histórico", history.items().len())
            }
        })
        .unwrap_or_else(|| "Histórico indisponível".into());
    #[cfg(not(target_os = "macos"))]
    let count = {
        let _ = cx;
        "Disponível no macOS".to_owned()
    };
    column()
        .gap(spacing::S5)
        .child(
            panel()
                .child(preference(
                    "Histórico do ClipX",
                    "Textos copiados e itens fixados são armazenados localmente.",
                    badge(count),
                ))
                .child(divider())
                .child(row().p(spacing::S4).gap(spacing::S2).child(action_button(
                    "clipx-data-folder",
                    "Abrir pasta do ClipX",
                    SettingsAction::ClipXFolder,
                    handler,
                ))),
        )
        .child(panel().child(preference(
            "Limpeza de dados",
            "Análise e limpeza com revisão do impacto serão adicionadas em uma próxima etapa.",
            badge("Em implementação"),
        )))
}
