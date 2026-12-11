use super::super::state::{Dialog, Filters, Scenario, Section};
use super::{Action, DrivesView};
use crate::{
    components::{TextRole, column, row, text},
    state::use_theme,
    theme::RgbExt,
};
use gpui_kit::{
    Context, Div, Stateful,
    component::{Icon, Selectable, button::ButtonVariants},
    prelude::*,
    px,
};

impl DrivesView {
    fn navigation_button(
        &self,
        section: Section,
        cx: &mut Context<Self>,
    ) -> gpui_kit::component::button::Button {
        let theme = use_theme();
        let selected = self.explorer.section == section;
        self.action_button(
            ("section", section as usize),
            if section == Section::Providers {
                "Configurações"
            } else {
                section.label()
            },
            section.icon(),
            Action::Navigate(section),
            cx,
        )
        .ghost()
        .selected(selected)
        .w_full()
        .h(px(30.))
        .text_color(
            if selected {
                theme.foreground
            } else {
                theme.muted_foreground
            }
            .rgb(),
        )
        .when(selected, |el| {
            el.bg(theme.hover.rgb())
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        })
    }
    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        column()
            .w(px(212.))
            .flex_none()
            .h_full()
            .bg(theme.sidebar.rgb())
            .border_r_1()
            .border_color(theme.border.rgb())
            .pt(px(if cfg!(target_os = "macos") { 44. } else { 16. }))
            .pl(px(10.))
            .pr(px(12.))
            .pb(px(14.))
            .gap(px(16.))
            .child(
                row()
                    .min_h(px(32.))
                    .items_center()
                    .gap(px(8.))
                    .pl(px(4.))
                    .child(
                        column()
                            .size(px(26.))
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.))
                            .bg(theme.brand.rgb())
                            .child(
                                Icon::default()
                                    .path("stack.svg")
                                    .size(px(16.))
                                    .text_color(theme.accent.rgb()),
                            ),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(
                                text(TextRole::Label, "DriX")
                                    .text_size(px(14.))
                                    .line_height(px(15.4))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                            )
                            .child(
                                text(TextRole::Metadata, "Espaço pessoal")
                                    .text_size(px(11.))
                                    .line_height(px(15.4)),
                            ),
                    )
                    .child(
                        self.action_button(
                            "quick-search",
                            "",
                            "search.svg",
                            Action::Dialog(Dialog::Search),
                            cx,
                        )
                        .ghost()
                        .w(px(36.))
                        .accessibility_label("Busca rápida · ⌘/Ctrl+K"),
                    ),
            )
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .gap(px(16.))
                    .child(
                        column().gap(px(8.)).children(
                            [Section::All, Section::Recent, Section::Favorites]
                                .into_iter()
                                .map(|section| self.navigation_button(section, cx)),
                        ),
                    )
                    .child(
                        column()
                            .child(
                                row()
                                    .h(px(30.))
                                    .items_center()
                                    .justify_between()
                                    .pl(px(8.))
                                    .child(
                                        text(TextRole::Metadata, "Provedores").text_size(px(11.)),
                                    )
                                    .child(
                                        self.action_button(
                                            "manage-providers",
                                            "",
                                            "add.svg",
                                            Action::Navigate(Section::Providers),
                                            cx,
                                        )
                                        .ghost()
                                        .text_color(theme.muted_foreground.rgb())
                                        .accessibility_label("Gerenciar provedores"),
                                    ),
                            )
                            .child(self.navigation_button(Section::OneDrive, cx)),
                    )
                    .child(
                        column()
                            .mt_auto()
                            .gap(px(2.))
                            .child(self.navigation_button(Section::Trash, cx))
                            .child(self.navigation_button(Section::Providers, cx)),
                    ),
            )
    }
    pub(super) fn titlebar(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let mut path = self.explorer.ancestors(self.explorer.folder);
        let current = path.pop();
        let root_icon = if self.explorer.section == Section::All {
            "folder.svg"
        } else {
            self.explorer.section.icon()
        };
        let mut bar = row()
            .h(px(48.))
            .flex_none()
            .items_center()
            .pl(px(16.))
            .pr(px(12.))
            .gap(px(6.))
            .border_b_1()
            .border_color(theme.border.rgb())
            .child(
                Icon::default()
                    .path(root_icon)
                    .size(px(16.))
                    .flex_none()
                    .text_color(theme.muted_foreground.rgb()),
            );
        if let Some((_, name)) = current {
            bar = bar.child(
                crate::components::small_button("breadcrumb-root")
                    .ghost()
                    .h(px(30.))
                    .px(px(8.))
                    .text_size(px(13.))
                    .label(self.explorer.section.label())
                    .on_click(
                        cx.listener(|view, _, window, cx| view.act(Action::Root, window, cx)),
                    ),
            );
            for (id, ancestor) in path {
                bar = bar.child(
                    row()
                        .id(("breadcrumb", id))
                        .min_w_0()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            Icon::default()
                                .path("chevron_right.svg")
                                .size(px(16.))
                                .text_color(theme.muted_foreground.rgb()),
                        )
                        .child(
                            crate::components::small_button(("ancestor", id))
                                .ghost()
                                .h(px(30.))
                                .px(px(8.))
                                .text_size(px(13.))
                                .label(ancestor)
                                .on_click(cx.listener(move |view, _, window, cx| {
                                    view.act(Action::Open(id), window, cx)
                                })),
                        ),
                );
            }
            bar = bar
                .child(
                    Icon::default()
                        .path("chevron_right.svg")
                        .size(px(16.))
                        .text_color(theme.muted_foreground.rgb()),
                )
                .child(
                    text(TextRole::SmallLabel, name)
                        .truncate()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                );
        } else {
            bar = bar.child(
                text(TextRole::SmallLabel, self.explorer.section.label())
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            );
        }
        bar
    }
    pub(super) fn demo_banner(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        row()
            .flex_none()
            .min_h(px(40.))
            .px(px(16.))
            .py(px(4.))
            .gap(px(8.))
            .items_center()
            .bg(theme.brand.rgb())
            .child(text(TextRole::SmallLabel, "Demonstração").text_color(theme.accent.rgb()))
            .child(
                text(TextRole::Metadata, "Dados fictícios · apenas nesta janela")
                    .flex_1()
                    .truncate(),
            )
            .child(
                self.action_button(
                    "demo-scenarios",
                    "Cenários",
                    "settings.svg",
                    Action::Dialog(Dialog::Filters),
                    cx,
                )
                .ghost(),
            )
            .child(
                self.action_button("exit-demo", "Sair", "dismiss.svg", Action::Demo(false), cx)
                    .ghost()
                    .accessibility_label("Sair da demonstração e descartar os dados"),
            )
    }
    pub(super) fn cloud_status(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        column()
            .flex_none()
            .px(px(16.))
            .gap(px(6.))
            .when(
                !self.explorer.demo
                    && (self.cloud.authenticating
                        || self.cloud.restoring
                        || self.cloud.disconnecting),
                |el| {
                    el.child(
                        text(
                            TextRole::Body,
                            if self.cloud.authenticating {
                                "Aguardando autorização no navegador…"
                            } else if self.cloud.restoring {
                                "Restaurando conexão…"
                            } else {
                                "Desconectando…"
                            },
                        )
                        .py(px(8.)),
                    )
                },
            )
            .when(!self.explorer.demo, |el| {
                el.when_some(self.cloud.error.clone(), |el, message| {
                    el.child(
                        column()
                            .py(px(8.))
                            .gap(px(6.))
                            .child(
                                text(TextRole::Body, message)
                                    .text_color(theme.error.rgb())
                                    .whitespace_normal(),
                            )
                            .child(self.action_button(
                                "cloud-retry",
                                "Tentar novamente",
                                "arrow_sync.svg",
                                if self.cloud.retry_append {
                                    Action::MoreCloud
                                } else if self.cloud.account.is_some() {
                                    Action::RefreshCloud
                                } else {
                                    Action::Connect
                                },
                                cx,
                            )),
                    )
                })
            })
    }
    pub(super) fn cloud_pagination(&self, cx: &mut Context<Self>) -> Div {
        column().flex_none().items_center().when(
            !self.explorer.demo
                && self.cloud.account.is_some()
                && matches!(self.explorer.section, Section::All | Section::OneDrive)
                && self
                    .cloud
                    .next
                    .get(&self.explorer.folder)
                    .is_some_and(|next| next.is_some()),
            |el| {
                el.child(self.action_button(
                    "load-more",
                    if self.cloud.loading {
                        "Carregando…"
                    } else {
                        "Carregar mais"
                    },
                    "arrow_sync.svg",
                    Action::MoreCloud,
                    cx,
                ))
            },
        )
    }
    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let title = self
            .explorer
            .folder_item()
            .map(|item| item.name.as_str())
            .unwrap_or(
                if matches!(self.explorer.section, Section::All | Section::OneDrive) {
                    "Arquivos"
                } else {
                    self.explorer.section.label()
                },
            );
        row().min_h(px(48.)).flex_none().items_center().pl(px(16.)).pr(px(12.)).gap(px(8.))
            .border_b_1().border_color(theme.border.rgb())
            .child(column().flex_1().min_w_0().child(text(TextRole::SmallLabel,title.to_owned()).truncate().font_weight(gpui_kit::FontWeight::SEMIBOLD)))
            .child(row().flex_none().flex_wrap().items_center().justify_end().gap(px(8.))
                .when(!self.explorer.query.is_empty(), |el| el.child(self.action_button("clear-search","","dismiss.svg",Action::ClearSearch,cx).ghost().accessibility_label("Limpar busca")))
                .child(self.action_button("refresh","Atualizar","cloud.svg",
                    if self.explorer.demo { Action::Scenario(Scenario::Ready) } else { Action::RefreshCloud },cx))
                .child(self.action_button("filters",if self.explorer.filters == Filters::default() { "Filtrar" } else { "Filtrar •" },"filter.svg",Action::Dialog(Dialog::Filters),cx))
                .child(self.action_button("view-list","","list.svg",Action::Cards(false),cx).selected(!self.explorer.cards)
                    .when(!self.explorer.cards, |el| el.bg(theme.hover.rgb()).text_color(theme.accent.rgb())).accessibility_label("Visualização em lista"))
                .child(self.action_button("view-cards","","apps.svg",Action::Cards(true),cx).selected(self.explorer.cards)
                    .when(self.explorer.cards, |el| el.bg(theme.hover.rgb()).text_color(theme.accent.rgb())).accessibility_label("Visualização em cartões"))
                .when(self.explorer.demo && self.explorer.section != Section::Trash, |el| el
                    .child(self.action_button("upload","Enviar","arrow_upload.svg",Action::Unavailable("O envio de arquivos para a nuvem ainda não está disponível. Nenhum arquivo foi enviado."),cx))
                    .child(self.action_button("new-folder","Nova pasta","add.svg",Action::Dialog(Dialog::Folder),cx).primary())))
    }
    pub(super) fn footer(&self) -> Div {
        let theme = use_theme();
        row()
            .h(px(36.))
            .flex_none()
            .items_center()
            .px(px(16.))
            .border_t_1()
            .border_color(theme.border.rgb())
            .child(
                text(
                    TextRole::Metadata,
                    format!(
                        "{} {}{}{}",
                        self.results.len(),
                        if self.results.len() == 1 {
                            "item"
                        } else {
                            "itens"
                        },
                        if self.explorer.demo {
                            " · Demonstração"
                        } else {
                            if self.cloud.account.is_some() {
                                " · OneDrive · Itens carregados nesta sessão"
                            } else {
                                " · Nenhuma conta conectada"
                            }
                        },
                        if self.explorer.query.is_empty() {
                            String::new()
                        } else {
                            format!(" · Busca: {}", self.explorer.query)
                        }
                    ),
                )
                .text_size(px(11.))
                .truncate(),
            )
    }
    pub(super) fn providers(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = use_theme();
        column().id("providers-scroll").flex_1().min_h_0().overflow_y_scroll().p(px(32.)).gap(px(20.))
            .child(text(TextRole::PageTitle, "Provedores").text_size(px(24.)))
            .child(text(TextRole::Body, "Gerencie as contas de armazenamento do DriX."))
            .child(column().p(px(16.)).gap(px(12.)).rounded(px(8.)).border_1().border_color(theme.border.rgb()).bg(theme.card.rgb())
                .child(row().items_center().gap(px(12.))
                    .child(Icon::default().path("cloud.svg").size(px(24.)).text_color(theme.muted_foreground.rgb()))
                    .child(column().flex_1().child(text(TextRole::Label,"OneDrive")).child(text(TextRole::Metadata,self.cloud.account.clone().unwrap_or_else(|| "Conta Microsoft pessoal · Não conectado".into()))))
                    .child(self.action_button("connect", if self.cloud.authenticating { "Cancelar login" } else if self.cloud.disconnecting { "Desconectando…" } else if self.cloud.restoring { "Restaurando…" } else if self.cloud.account.is_some() { "Desconectar" } else { "Conectar" }, "cloud.svg", if self.cloud.authenticating { Action::CancelLogin } else if self.cloud.account.is_some() { Action::Disconnect } else { Action::Connect }, cx)))
                .child(text(TextRole::Body,"Acesso de leitura aos seus arquivos. As pastas são carregadas conforme você navega.").whitespace_normal())
                .child(self.action_button("index", "Atualizar índice completo", "arrow_sync.svg", Action::Unavailable("A indexação completa ainda não está disponível. Navegue pelas pastas para carregar seus arquivos."), cx)))
            .child(text(TextRole::SmallLabel,"Próximos provedores"))
            .children([("Google Drive", theme.google_drive), ("Dropbox", theme.dropbox)].into_iter().enumerate().map(|(index,(name,color))|
                row().id(("provider-card",index)).items_center().gap(px(12.)).p(px(16.)).rounded(px(8.)).border_1().border_color(theme.border.rgb())
                    .child(Icon::default().path("cloud.svg").size(px(24.)).text_color(color.rgb()))
                    .child(text(TextRole::Label,name).flex_1()).child(text(TextRole::Metadata,"Em breve"))))
            .when(!self.explorer.demo, |el| el.child(self.action_button("providers-demo", "Explorar demonstração", "apps.svg", Action::Demo(true), cx).primary()))
    }
    pub(super) fn scenario_actions(&self, cx: &mut Context<Self>) -> Div {
        column()
            .gap(px(6.))
            .child(text(TextRole::SmallLabel, "Cenários da demonstração"))
            .children(
                [
                    (Scenario::Ready, "Conteúdo"),
                    (Scenario::Loading, "Carregando"),
                    (Scenario::Error, "Erro recuperável"),
                    (Scenario::Empty, "Lista vazia"),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, (scenario, label))| {
                    self.action_button(
                        ("scenario", index),
                        label,
                        "apps.svg",
                        Action::Scenario(scenario),
                        cx,
                    )
                    .selected(self.explorer.scenario == scenario)
                    .track_focus(&self.filter_focus[index + 10])
                }),
            )
    }
}
