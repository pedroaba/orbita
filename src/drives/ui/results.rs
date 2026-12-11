use super::super::state::{Item, Provider, Scenario, Section};
use super::{Action, DrivesView};
use crate::{
    components::{TextRole, column, row, text},
    state::use_theme,
    theme::RgbExt,
};
use gpui_kit::{
    Context, Div, ObjectFit, Stateful, StyledImage, Window,
    component::{Icon, button::ButtonVariants},
    img,
    prelude::*,
    px, uniform_list,
};

impl DrivesView {
    pub(super) fn render_results(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = use_theme();
        let mut panel = column()
            .id("drix-results")
            .role(gpui_kit::Role::ListBox)
            .aria_label("Arquivos e pastas")
            .aria_description(
                "Use as setas para selecionar e Enter para abrir. Escape fecha os detalhes.",
            )
            .track_focus(&self.results_focus)
            .tab_index(0)
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden();
        if !self.explorer.demo && self.cloud.account.is_none() {
            return panel.child(self.welcome_empty_state(window, cx));
        }
        if self.global_loading() && (self.results.is_empty() || self.explorer.demo) {
            return panel.child(crate::components::loading_placeholder(
                self.explorer.cards,
                self.columns,
            ));
        }
        if !self.explorer.demo && self.results.is_empty() && self.cloud.error.is_some() {
            return panel.child(column().flex_1().p(px(24.)).child(text(
                TextRole::Body,
                "Não foi possível carregar esta pasta. Use Tentar novamente acima.",
            )));
        }
        if self.explorer.scenario == Scenario::Error {
            return panel.child(
                column()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .p(px(24.))
                    .child(
                        text(TextRole::CardTitle, "Não foi possível carregar os arquivos")
                            .text_color(theme.error.rgb())
                            .whitespace_normal(),
                    )
                    .child(
                        text(
                            TextRole::Body,
                            "Erro simulado para experimentar a recuperação.",
                        )
                        .whitespace_normal(),
                    )
                    .child(self.action_button(
                        "retry",
                        "Tentar novamente",
                        "arrow_sync.svg",
                        Action::Scenario(Scenario::Ready),
                        cx,
                    )),
            );
        }
        if self.results.is_empty() {
            let (title, description) = if self.explorer.section == Section::Trash {
                (
                    "A lixeira está vazia",
                    "A demonstração não possui arquivos excluídos.",
                )
            } else if !self.explorer.query.is_empty() || self.explorer.filters != Default::default()
            {
                ("Nenhum resultado", "Tente outro texto ou limpe os filtros.")
            } else if self.explorer.section == Section::Favorites {
                (
                    "Nenhum favorito",
                    "Selecione um arquivo e adicione aos favoritos nos detalhes.",
                )
            } else {
                (
                    "Esta pasta está vazia",
                    if self.explorer.demo {
                        "Crie uma pasta fictícia ou navegue para outra seção."
                    } else {
                        "Esta pasta não contém arquivos ou subpastas."
                    },
                )
            };
            return panel.child(
                self.illustrated_empty_state("drix-empty-results", title, description, window)
                    .when(self.explorer.scenario == Scenario::Empty, |el| {
                        el.child(
                            self.action_button(
                                "restore-content",
                                "Voltar ao conteúdo",
                                "arrow_sync.svg",
                                Action::Scenario(Scenario::Ready),
                                cx,
                            )
                            .mt(px(24.)),
                        )
                    }),
            );
        }
        let cards = self.explorer.cards;
        let columns = if cards { self.columns } else { 1 };
        if !cards {
            panel = panel.child(
                row()
                    .h(px(33.))
                    .flex_none()
                    .items_center()
                    .bg(theme.sidebar.rgb())
                    .children(
                        ["Nome", "Modificado", "Tamanho", "Provedor"]
                            .into_iter()
                            .enumerate()
                            .map(|(index, label)| {
                                column()
                                    .id(("table-heading", index))
                                    .flex_1()
                                    .min_w_0()
                                    .pl(px(16.))
                                    .pr(px(12.))
                                    .child(
                                        text(TextRole::Metadata, label)
                                            .text_size(px(12.))
                                            .line_height(px(16.8)),
                                    )
                            }),
                    ),
            );
        }
        let view = cx.entity().downgrade();
        panel.child(
            uniform_list(
                "drix-files",
                self.results.len().div_ceil(columns),
                move |range, _, cx| {
                    let Some(view) = view.upgrade() else {
                        return Vec::new();
                    };
                    view.update(cx, |view, cx| {
                        range
                            .map(|index| {
                                if cards {
                                    row()
                                        .w_full()
                                        .h(px(188.))
                                        .px(px(16.))
                                        .py(px(6.))
                                        .gap(px(12.))
                                        .children((0..columns).map(|col| {
                                            let item =
                                                view.results.get(index * columns + col).cloned();
                                            column().flex_1().min_w_0().h_full().when_some(
                                                item,
                                                |el, item| {
                                                    if !view.global_loading() {
                                                        view.ensure_preview(&item, cx);
                                                    }
                                                    el.child(view.file_card(&item, cx))
                                                },
                                            )
                                        }))
                                        .into_any_element()
                                } else {
                                    view.file_row(&view.results[index].clone(), cx)
                                        .into_any_element()
                                }
                            })
                            .collect()
                    })
                },
            )
            .track_scroll(&self.scroll)
            .flex_1()
            .min_h_0()
            .w_full(),
        )
    }
    fn illustrated_empty_state(
        &self,
        id: &'static str,
        title: &str,
        description: &str,
        window: &Window,
    ) -> Stateful<Div> {
        let compact =
            window.viewport_size().height < px(680.) || window.viewport_size().width < px(1000.);
        let art = match crate::state::ThemeState::current() {
            crate::state::ThemeEnum::Light => crate::assets::DRIX_EMPTY_LIGHT,
            crate::state::ThemeEnum::Dark => crate::assets::DRIX_EMPTY_DARK,
        };
        column()
            .id(id)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .items_center()
            .justify_center()
            .p(px(if compact { 24. } else { 32. }))
            .child(
                column()
                    .w_full()
                    .max_w(px(720.))
                    .flex_none()
                    .items_center()
                    .child(
                        img(art)
                            .w(px(if compact { 282. } else { 360. }))
                            .h(px(if compact { 188. } else { 240. }))
                            .flex_none(),
                    )
                    .child(
                        text(TextRole::PageTitle, title.to_owned())
                            .text_size(px(if compact { 24. } else { 28. }))
                            .line_height(px(if compact { 32. } else { 36. }))
                            .font_weight(gpui_kit::FontWeight::NORMAL)
                            .whitespace_normal()
                            .text_center()
                            .mt(px(if compact { 16. } else { 28. })),
                    )
                    .child(
                        text(TextRole::Body, description.to_owned())
                            .text_size(px(if compact { 14. } else { 16. }))
                            .line_height(px(24.))
                            .whitespace_normal()
                            .text_center()
                            .mt(px(10.)),
                    ),
            )
    }

    fn welcome_empty_state(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let compact =
            window.viewport_size().height < px(680.) || window.viewport_size().width < px(1000.);
        self.illustrated_empty_state(
            "drix-welcome",
            "Seus arquivos, em um só lugar",
            "Conecte sua conta pessoal do OneDrive para acessar seus arquivos.",
            window,
        )
        .child(
            row()
                .w_full()
                .max_w(px(720.))
                .flex_none()
                .flex_wrap()
                .justify_center()
                .items_center()
                .gap(px(24.))
                .mt(px(if compact { 24. } else { 32. }))
                .child(
                    self.action_button_aligned(
                        "connect-onedrive",
                        if self.cloud.authenticating {
                            "Cancelar login"
                        } else if self.cloud.restoring {
                            "Restaurando conexão…"
                        } else {
                            "Conectar OneDrive"
                        },
                        "cloud.svg",
                        if self.cloud.authenticating {
                            Action::CancelLogin
                        } else {
                            Action::Connect
                        },
                        true,
                        cx,
                    )
                    .primary()
                    .h(px(42.))
                    .px(px(20.))
                    .min_w(px(228.)),
                )
                .child(
                    self.action_button_aligned(
                        "empty-demo",
                        "Explorar demonstração",
                        "apps.svg",
                        Action::Demo(true),
                        true,
                        cx,
                    )
                    .h(px(42.))
                    .px(px(20.))
                    .min_w(px(212.)),
                ),
        )
    }

    fn file_row(&self, item: &Item, cx: &mut Context<Self>) -> Stateful<Div> {
        // Tauri's shadcn table uses 0.875rem with the Onix 13px root.
        let theme = use_theme();
        let id = item.id;
        let selected = self.explorer.selected == Some(id);
        row()
            .id(("file-row", id))
            .w_full()
            .role(gpui_kit::Role::ListBoxOption)
            .aria_selected(selected)
            .aria_label(item.name.clone())
            .h(px(39.))
            .items_center()
            .bg(if selected {
                theme.selection
            } else {
                theme.background
            }
            .rgb())
            .hover(|style| {
                style.bg(if selected {
                    theme.selection
                } else {
                    theme.hover
                }
                .rgb())
            })
            .on_click(
                cx.listener(move |view, event: &gpui_kit::ClickEvent, window, cx| {
                    view.act(
                        if event.click_count() == 2 {
                            Action::Open(id)
                        } else {
                            Action::Select(id)
                        },
                        window,
                        cx,
                    );
                }),
            )
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(6.))
                    .pl(px(16.))
                    .pr(px(12.))
                    .child(
                        Icon::default()
                            .path(if item.directory {
                                "folder.svg"
                            } else {
                                "document.svg"
                            })
                            .size(px(16.))
                            .flex_none()
                            .text_color(theme.muted_foreground.rgb()),
                    )
                    .child(
                        column().flex_1().min_w_0().overflow_hidden().child(
                            text(TextRole::SmallLabel, item.name.clone())
                                .text_size(px(11.375))
                                .font_weight(gpui_kit::FontWeight::NORMAL)
                                .w_full()
                                .truncate(),
                        ),
                    )
                    .when(item.favorite, |el| {
                        el.child(
                            Icon::default()
                                .path("star.svg")
                                .size(px(12.))
                                .text_color(theme.muted_foreground.rgb()),
                        )
                    }),
            )
            .child(
                column().flex_1().min_w_0().pl(px(16.)).pr(px(12.)).child(
                    text(TextRole::Metadata, item.date())
                        .text_size(px(11.375))
                        .line_height(px(18.2)),
                ),
            )
            .child(
                column().flex_1().min_w_0().pl(px(16.)).pr(px(12.)).child(
                    text(TextRole::Metadata, item.size())
                        .text_size(px(11.375))
                        .line_height(px(18.2)),
                ),
            )
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(6.))
                    .pl(px(16.))
                    .pr(px(12.))
                    .child(
                        Icon::default()
                            .path("cloud.svg")
                            .size(px(16.))
                            .flex_none()
                            .text_color(theme.muted_foreground.rgb()),
                    )
                    .child(
                        text(TextRole::Metadata, item.provider.label())
                            .text_size(px(11.375))
                            .line_height(px(18.2))
                            .truncate(),
                    ),
            )
    }

    fn file_card(&self, item: &Item, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = use_theme();
        let id = item.id;
        let selected = self.explorer.selected == Some(id);
        let background = match crate::state::ThemeState::current() {
            crate::state::ThemeEnum::Light => "images/drix-details-light.svg",
            crate::state::ThemeEnum::Dark => "images/drix-details-dark.svg",
        };
        let glyph = if item.directory {
            "folder.svg"
        } else {
            "document.svg"
        };
        column()
            .id(("file-card", id))
            .role(gpui_kit::Role::ListBoxOption)
            .aria_selected(selected)
            .aria_label(item.name.clone())
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .rounded(px(10.))
            .bg(if selected {
                theme.selection
            } else {
                theme.card
            }
            .rgb())
            .border_1()
            .border_color(
                if selected {
                    theme.focus
                } else {
                    theme.input_border
                }
                .rgb(),
            )
            .hover(move |style| {
                style.border_color(if selected { theme.focus } else { theme.accent }.rgb())
            })
            .on_click(
                cx.listener(move |view, event: &gpui_kit::ClickEvent, window, cx| {
                    view.act(
                        if event.click_count() == 2 {
                            Action::Open(id)
                        } else {
                            Action::Select(id)
                        },
                        window,
                        cx,
                    )
                }),
            )
            .child(
                column()
                    .relative()
                    .h(px(104.))
                    .w_full()
                    .flex_none()
                    .overflow_hidden()
                    .items_center()
                    .justify_center()
                    .bg(theme.brand.rgb())
                    .child(
                        img(background)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Fill)
                            .opacity(if selected { 1. } else { 0.72 }),
                    )
                    .child(column().relative().items_center().justify_center().child(
                        if let Some(asset) = super::inspector::file_art(item) {
                            img(asset).size(px(52.)).into_any_element()
                        } else {
                            Icon::default()
                                .path(glyph)
                                .size(px(if selected { 48. } else { 42. }))
                                .text_color(theme.accent.rgb())
                                .into_any_element()
                        },
                    ))
                    .when_some(self.media_preview(item, ObjectFit::Cover), |el, preview| {
                        el.child(column().absolute().inset_0().size_full().child(preview))
                    }),
            )
            .child(
                column()
                    .w_full()
                    .min_w_0()
                    .flex_1()
                    .px(px(12.))
                    .py(px(9.))
                    .gap(px(7.))
                    .border_t_1()
                    .border_color(theme.border.rgb())
                    .child(
                        row()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                text(TextRole::SmallLabel, item.name.clone())
                                    .text_size(px(14.))
                                    .line_height(px(19.))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .flex_1()
                                    .min_w_0()
                                    .truncate(),
                            )
                            .when(item.favorite, |el| {
                                el.child(
                                    Icon::default()
                                        .path("star.svg")
                                        .size(px(12.))
                                        .flex_none()
                                        .text_color(theme.accent.rgb()),
                                )
                            }),
                    )
                    .child(
                        row()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                row()
                                    .flex_none()
                                    .items_center()
                                    .gap(px(4.))
                                    .when(item.provider == Provider::OneDrive, |el| {
                                        el.child(
                                            img("provider-icons/onedrive.svg")
                                                .size(px(13.))
                                                .flex_none(),
                                        )
                                    })
                                    .when(item.provider != Provider::OneDrive, |el| {
                                        el.child(
                                            Icon::default()
                                                .path("cloud.svg")
                                                .size(px(12.))
                                                .flex_none()
                                                .text_color(theme.accent.rgb()),
                                        )
                                    })
                                    .child(
                                        text(TextRole::Metadata, item.provider.label())
                                            .text_size(px(10.))
                                            .line_height(px(14.)),
                                    ),
                            )
                            .child(text(TextRole::Metadata, "·").flex_none())
                            .child(
                                Icon::default()
                                    .path(if item.directory {
                                        "folder.svg"
                                    } else {
                                        "database.svg"
                                    })
                                    .size(px(12.))
                                    .flex_none()
                                    .text_color(theme.muted_foreground.rgb()),
                            )
                            .child(
                                text(
                                    TextRole::Metadata,
                                    if item.directory {
                                        "Pasta".into()
                                    } else {
                                        item.size()
                                    },
                                )
                                .text_size(px(10.))
                                .line_height(px(14.))
                                .flex_none(),
                            )
                            .when(item.directory, |el| {
                                el.child(text(TextRole::Metadata, "·").flex_none())
                                    .child(
                                        Icon::default()
                                            .path("calendar.svg")
                                            .size(px(12.))
                                            .flex_none()
                                            .text_color(theme.muted_foreground.rgb()),
                                    )
                                    .child(
                                        text(TextRole::Metadata, item.date())
                                            .text_size(px(10.))
                                            .line_height(px(14.))
                                            .min_w_0()
                                            .truncate(),
                                    )
                            }),
                    ),
            )
    }
}
