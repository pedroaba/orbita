use super::super::state::{Dialog, ItemType, Provider, SortOrder};
use super::{Action, DrivesView};
use crate::{
    components::{InputStyle, TextRole, column, divider, input, row, text},
    state::use_theme,
    theme::RgbExt,
};
use gpui_kit::{
    Context, Div, Focusable, MouseButton, Stateful, Window,
    component::{Icon, Selectable, button::ButtonVariants},
    prelude::*,
    px,
};

impl DrivesView {
    fn search_matches(&self, cx: &Context<Self>) -> Vec<super::super::state::Item> {
        let query = self.search.read(cx).value().trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        self.explorer
            .items
            .iter()
            .filter(|item| item.name.to_lowercase().contains(&query))
            .take(6)
            .cloned()
            .collect()
    }
    pub(super) fn cycle_dialog_focus(
        &self,
        reverse: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut handles = match self.dialog {
            Some(Dialog::Search) => {
                let mut handles = vec![self.search.read(cx).focus_handle(cx)];
                handles.extend(
                    self.filter_focus
                        .iter()
                        .take(self.search_matches(cx).len())
                        .cloned(),
                );
                handles.push(self.accept_focus.clone());
                handles
            }
            Some(Dialog::Folder) => vec![
                self.folder_name.read(cx).focus_handle(cx),
                self.accept_focus.clone(),
            ],
            Some(Dialog::Filters) => {
                let mut handles = self.filter_focus[..7].to_vec();
                handles.extend_from_slice(&self.filter_focus[14..18]);
                handles.push(self.filter_focus[9].clone());
                if self.explorer.demo {
                    handles.extend_from_slice(&self.filter_focus[10..14]);
                }
                handles.push(self.filter_focus[8].clone());
                handles.push(self.accept_focus.clone());
                handles
            }
            _ => Vec::new(),
        };
        handles.push(self.cancel_focus.clone());
        let current = handles.iter().position(|handle| handle.is_focused(window));
        let index = match current {
            Some(index) if reverse => (index + handles.len() - 1) % handles.len(),
            Some(index) => (index + 1) % handles.len(),
            None if reverse => handles.len() - 1,
            None => 0,
        };
        window.focus(&handles[index], cx);
    }
    pub(super) fn render_dialog(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = use_theme();
        let kind = self.dialog.expect("rendered only with a dialog");
        let title = match kind {
            Dialog::Search => "Busca rápida",
            Dialog::Filters => "Filtrar",
            Dialog::Folder => "Nova pasta",
            Dialog::Notice => "Recurso indisponível",
        };
        let content = match kind {
            Dialog::Search => self.search_dialog(cx),
            Dialog::Filters => self.filter_dialog(cx),
            Dialog::Folder => column()
                .gap(px(12.))
                .child(
                    text(
                        TextRole::Body,
                        format!(
                            "Demonstração · {}",
                            self.explorer
                                .folder_item()
                                .map(|item| item.name.as_str())
                                .unwrap_or("OneDrive")
                        ),
                    )
                    .whitespace_normal(),
                )
                .child(input(&self.folder_name, InputStyle::Default))
                .children(self.folder_error.as_ref().map(|error| {
                    text(TextRole::Body, error.clone())
                        .text_color(theme.error.rgb())
                        .whitespace_normal()
                }))
                .child(
                    row()
                        .justify_end()
                        .gap(px(8.))
                        .child(
                            self.action_button(
                                "cancel-folder",
                                "Cancelar",
                                "dismiss.svg",
                                Action::Dismiss,
                                cx,
                            )
                            .track_focus(&self.cancel_focus),
                        )
                        .child(
                            self.action_button(
                                "create-folder",
                                "Criar pasta",
                                "add.svg",
                                Action::CreateFolder,
                                cx,
                            )
                            .primary()
                            .track_focus(&self.accept_focus),
                        ),
                ),
            Dialog::Notice => column()
                .gap(px(16.))
                .child(text(TextRole::Body, self.notice.clone()).whitespace_normal())
                .child(
                    self.action_button(
                        "notice-close",
                        "Entendi",
                        "checkmark.svg",
                        Action::Dismiss,
                        cx,
                    )
                    .track_focus(&self.cancel_focus),
                ),
        };
        column()
            .id("drix-overlay")
            .absolute()
            .inset_0()
            .occlude()
            .bg(theme.overlay)
            .items_center()
            .justify_center()
            .p(px(24.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, window, cx| view.act(Action::Dismiss, window, cx)),
            )
            .child(
                column()
                    .id("drix-dialog")
                    .role(gpui_kit::Role::Dialog)
                    .aria_label(title)
                    .track_focus(&self.dialog_focus)
                    .occlude()
                    .w(px(match kind { Dialog::Filters => 600., Dialog::Search => 500., _ => 400. }))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p(px(if kind == Dialog::Filters { 24. } else { 20. }))
                    .gap(px(20.))
                    .rounded(px(if kind == Dialog::Filters { 16. } else { 8. }))
                    .bg(theme.card.rgb())
                    .border_1()
                    .border_color(theme.input_border.rgb())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        row().items_start().justify_between().gap(px(12.))
                            .child(column().gap(px(4.))
                                .child(text(if kind == Dialog::Filters { TextRole::SectionTitle } else { TextRole::CardTitle }, title))
                                .when(kind == Dialog::Filters, |el| el.child(text(TextRole::Body, "Refine os resultados por tipo, provedor e ordenação.").whitespace_normal())))
                            .when(kind == Dialog::Filters, |el| el.child(
                                self.action_button("close-filters", "", "dismiss.svg", Action::Dismiss, cx)
                                    .accessibility_label("Fechar filtros").ghost().track_focus(&self.cancel_focus))),
                    )
                    .child(content),
            )
    }
    fn search_dialog(&self, cx: &mut Context<Self>) -> Div {
        let matches = self.search_matches(cx);
        column()
            .gap(px(12.))
            .child(input(&self.search, InputStyle::Default))
            .child(
                column()
                    .min_h(px(160.))
                    .gap(px(4.))
                    .when(matches.is_empty(), |el| {
                        el.child(
                            text(
                                TextRole::Body,
                                if self.search.read(cx).value().trim().is_empty() {
                                    "Digite para pesquisar no catálogo da demonstração."
                                } else {
                                    "Nenhum resultado. Tente outro nome."
                                },
                            )
                            .whitespace_normal(),
                        )
                    })
                    .children(matches.into_iter().enumerate().map(|(index, item)| {
                        self.action_button(
                            ("search-result", item.id),
                            &item.name,
                            if item.directory {
                                "folder.svg"
                            } else {
                                "document.svg"
                            },
                            Action::SearchOpen(item.id),
                            cx,
                        )
                        .ghost()
                        .w_full()
                        .justify_start()
                        .overflow_hidden()
                        .track_focus(&self.filter_focus[index])
                    })),
            )
            .child(
                row()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        self.action_button(
                            "cancel-search",
                            "Cancelar",
                            "dismiss.svg",
                            Action::Dismiss,
                            cx,
                        )
                        .track_focus(&self.cancel_focus),
                    )
                    .child(
                        self.action_button(
                            "apply-search",
                            "Ver resultados",
                            "search.svg",
                            Action::ApplySearch,
                            cx,
                        )
                        .primary()
                        .track_focus(&self.accept_focus),
                    ),
            )
    }
    fn filter_heading(&self, label: &'static str, icon: &'static str) -> Stateful<Div> {
        row()
            .id(label)
            .items_center()
            .gap(px(10.))
            .child(Icon::default().path(icon).size(px(20.)))
            .child(text(TextRole::CardTitle, label))
    }

    fn filter_dialog(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        column().flex_shrink_0().gap(px(22.))
            .child(column().gap(px(14.))
                .child(self.filter_heading("Tipo de item", "document.svg"))
                .child(row().w_full().gap(px(10.)).children(
                    [ItemType::All, ItemType::Folders, ItemType::Files]
                        .into_iter().enumerate().map(|(index, kind)| {
                            self.action_button_aligned(
                                ("type", index), kind.label(),
                                if kind == ItemType::Folders { "folder.svg" } else { "document.svg" },
                                Action::Kind(kind), true, cx,
                            ).h(px(44.)).flex_1().min_w_0().rounded(px(10.))
                                .selected(self.explorer.filters.kind == kind)
                                .toggled(self.explorer.filters.kind == kind)
                                .when(self.explorer.filters.kind == kind, |el| el.bg(theme.selection.rgb()).border_color(theme.focus.rgb()).text_color(theme.accent.rgb()))
                                .track_focus(&self.filter_focus[index])
                        }),
                )))
            .child(divider())
            .child(column().gap(px(14.))
                .child(self.filter_heading("Provedores", "cloud.svg"))
                .child(row().w_full().flex_wrap().gap(px(10.))
                    .child(self.action_button_aligned("provider-all", "Todos", "cloud.svg", Action::Provider(None), true, cx)
                        .h(px(44.)).flex_1().rounded(px(10.))
                        .selected(self.explorer.filters.provider.is_none())
                        .toggled(self.explorer.filters.provider.is_none())
                        .when(self.explorer.filters.provider.is_none(), |el| el.bg(theme.selection.rgb()).border_color(theme.focus.rgb()).text_color(theme.accent.rgb()))
                        .track_focus(&self.filter_focus[3]))
                    .children(Provider::ALL.into_iter().enumerate().map(|(index, provider)| {
                        self.action_button_aligned(("provider", index), provider.label(), "cloud.svg", Action::Provider(Some(provider)), true, cx)
                            .h(px(44.)).flex_1().rounded(px(10.))
                            .selected(self.explorer.filters.provider == Some(provider))
                            .toggled(self.explorer.filters.provider == Some(provider))
                            .when(self.explorer.filters.provider == Some(provider), |el| el.bg(theme.selection.rgb()).border_color(theme.focus.rgb()).text_color(theme.accent.rgb()))
                            .track_focus(&self.filter_focus[index + 4])
                    }))))
            .child(divider())
            .child(column().gap(px(14.))
                .child(self.filter_heading("Ordenar por", "arrow_sort.svg"))
                .children(SortOrder::ALL.chunks(2).enumerate().map(|(row_index, orders)| {
                    row().w_full().gap(px(10.)).children(orders.iter().copied().enumerate().map(|(column_index, sort)| {
                        let index = row_index * 2 + column_index;
                        let selected = self.explorer.filters.sort == sort;
                        self.action_button_aligned(("sort-option", index), sort.label(),
                            match sort {
                                SortOrder::NameAscending => "text_sort_ascending.svg",
                                SortOrder::NameDescending => "text_sort_descending.svg",
                                _ => "clock.svg",
                            }, Action::Sort(sort), true, cx)
                            .h(px(44.)).flex_1().min_w_0().rounded(px(10.))
                            .selected(selected).toggled(selected)
                            .when(selected, |el| el.bg(theme.selection.rgb()).border_color(theme.focus.rgb()).text_color(theme.accent.rgb()))
                            .track_focus(&self.filter_focus[index + 14])
                    }))
                }))
                .child(self.action_button("section-only", "Buscar somente nesta pasta",
                    if self.explorer.filters.current_section_only { "checkbox_checked.svg" } else { "checkbox_unchecked.svg" }, Action::CurrentSection, cx)
                    .ghost().h(px(36.)).justify_start()
                    .selected(self.explorer.filters.current_section_only)
                    .toggled(self.explorer.filters.current_section_only)
                    .tooltip("Durante a busca, limita os resultados à pasta atual. Recentes e Favoritos mantêm seu próprio escopo.")
                    .track_focus(&self.filter_focus[9])))
            .when(self.explorer.demo, |el| el.child(self.scenario_actions(cx)))
            .child(divider())
            .child(row().justify_end().gap(px(12.))
                .child(self.action_button("clear-filters", "Limpar filtros", "dismiss.svg", Action::ClearFilters, cx)
                    .h(px(44.)).px(px(16.)).rounded(px(10.)).track_focus(&self.filter_focus[8]))
                .child(self.action_button("filters-done", "Concluir", "checkmark.svg", Action::Dismiss, cx)
                    .primary().h(px(44.)).px(px(22.)).rounded(px(10.)).track_focus(&self.accept_focus)))
    }
}
