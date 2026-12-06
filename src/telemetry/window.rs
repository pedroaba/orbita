use gpui_kit::{
    AnyWindowHandle, App, ClipboardItem, Context, Entity, FocusHandle, Global, ScrollStrategy,
    UniformListScrollHandle, Window,
    component::{
        Disableable, Selectable, Sizable,
        button::ButtonVariants,
        h_resizable,
        input::{InputEvent, InputState},
        resizable_panel,
        text::TextView,
    },
    prelude::*,
    px, size, uniform_list,
};
use std::path::PathBuf;

use super::logs::{self, Entry, Filter, Snapshot};
use crate::{
    components::{
        InputStyle, TextRole, button, column, input, prepare_window, row, text, window_frame,
        window_options,
    },
    state::use_theme,
    theme::{RgbExt, spacing},
};

struct LogsWindow(AnyWindowHandle);
impl Global for LogsWindow {}

gpui_kit::actions!(telemetry, [OpenLogs]);

pub(crate) fn open(cx: &mut App) {
    // Menu actions can run while the active window is already borrowed. Defer
    // before updating its handle so reopening does not create a second window.
    cx.defer(|cx| {
        if let Err(error) = open_window(cx) {
            super::error("Logs do Órbita", &error.to_string());
            if let Err(notice_error) = crate::components::show_notice(
                "Não foi possível abrir os logs",
                error.to_string(),
                cx,
            ) {
                eprintln!("Não foi possível abrir o aviso dos logs: {notice_error}");
            }
        }
    });
}

fn open_window(cx: &mut App) -> gpui_kit::Result<()> {
    if let Some(handle) = cx.try_global::<LogsWindow>().map(|state| state.0)
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return Ok(());
    }
    let mut options = window_options("Logs do Órbita", 940., 688., cx);
    options.window_min_size = Some(size(px(720.), px(480.)));
    let (handle, _) = gpui_kit::open_window(options, cx, |window, cx| {
        prepare_window("Logs do Órbita", window);
        cx.new(|cx| LogsView::new(window, cx))
    })?;
    cx.set_global(LogsWindow(handle));
    Ok(())
}

struct LogsView {
    paths: Vec<PathBuf>,
    snapshot: Snapshot,
    filter: Filter,
    search: Entity<InputState>,
    query: String,
    matches: Vec<usize>,
    selected: Option<usize>,
    list_focus: FocusHandle,
    scroll: UniformListScrollHandle,
    loading: bool,
}

impl LogsView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (paths, snapshot) = match logs::directories() {
            Ok(paths) => (paths, Snapshot::default()),
            Err(error) => (
                Vec::new(),
                Snapshot {
                    issues: vec![error.to_string()],
                    ..Default::default()
                },
            ),
        };
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Buscar nos logs"));
        cx.subscribe(&search, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                view.apply_query(cx);
            }
        })
        .detach();
        let mut view = Self {
            paths,
            snapshot,
            filter: Filter::All,
            search,
            query: String::new(),
            matches: Vec::new(),
            selected: None,
            list_focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            loading: false,
        };
        view.reload(cx);
        view
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if self.loading || self.paths.is_empty() {
            return;
        }
        self.loading = true;
        cx.notify();
        let paths = self.paths.clone();
        let task = cx.background_spawn(async move { logs::load(&paths) });
        cx.spawn(async move |view, cx| {
            let snapshot = task.await;
            let _ = view.update(cx, |view, cx| {
                view.loading = false;
                view.selected = view.selected_entry().and_then(|previous| {
                    snapshot.entries.iter().position(|entry| {
                        entry.timestamp_ns == previous.timestamp_ns
                            && entry.record == previous.record
                    })
                });
                view.snapshot = snapshot;
                view.apply_query(cx);
                view.scroll_to_selection();
            });
        })
        .detach();
    }

    fn apply_query(&mut self, cx: &mut Context<Self>) {
        self.query = self.search.read(cx).value().to_string();
        self.refilter(cx);
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        self.matches = self
            .snapshot
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| entry.matches(self.filter, &self.query).then_some(index))
            .collect();
        if self
            .selected
            .is_none_or(|index| !self.matches.contains(&index))
        {
            self.selected = self.matches.first().copied();
        }
        cx.notify();
    }

    fn navigate(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Some(last) = self.matches.len().checked_sub(1) else {
            return false;
        };
        let current = self
            .selected
            .and_then(|selected| self.matches.iter().position(|index| *index == selected))
            .unwrap_or(0);
        let next = match key {
            "up" => current.saturating_sub(1),
            "down" => (current + 1).min(last),
            "home" => 0,
            "end" => last,
            _ => return false,
        };
        self.selected = self.matches.get(next).copied();
        self.scroll.scroll_to_item(next, ScrollStrategy::Top);
        cx.notify();
        true
    }

    fn entry_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().downgrade();
        let theme = use_theme();
        uniform_list(
            "orbita-log-entries",
            self.matches.len(),
            move |range, _, cx| {
                let Some(view) = entity.upgrade() else {
                    return Vec::new();
                };
                let model = view.read(cx);
                range
                    .filter_map(|row_index| {
                        let &index = model.matches.get(row_index)?;
                        let entry = &model.snapshot.entries[index];
                        let handle = entity.clone();
                        Some(
                            gpui_kit::component::list::ListItem::new(index)
                                .accessibility_label(summary(entry))
                                .py_0()
                                .h(px(34.))
                                .min_w_0()
                                .gap_2()
                                .items_center()
                                .px(spacing::S2)
                                .when(model.selected == Some(index), |row| {
                                    row.bg(theme.selection.rgb())
                                })
                                .child(
                                    row()
                                        .w_full()
                                        .min_w_0()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            text(TextRole::Metadata, date(entry))
                                                .w(px(92.))
                                                .flex_none(),
                                        )
                                        .child(
                                            text(TextRole::Metadata, entry.level())
                                                .w(px(92.))
                                                .flex_none()
                                                .text_color(if entry.is_error() {
                                                    theme.error.rgb()
                                                } else {
                                                    theme.muted_foreground.rgb()
                                                })
                                                .truncate(),
                                        )
                                        .child(
                                            text(TextRole::SmallLabel, summary(entry))
                                                .min_w_0()
                                                .truncate(),
                                        ),
                                )
                                .on_click(move |_, window, cx| {
                                    let _ = handle.update(cx, |view, cx| {
                                        window.focus(&view.list_focus, cx);
                                        view.selected = Some(index);
                                        cx.notify();
                                    });
                                }),
                        )
                    })
                    .collect()
            },
        )
        .size_full()
        .track_scroll(&self.scroll)
    }

    fn scroll_to_selection(&mut self) {
        if let Some(index) = self.selected
            && let Some(position) = self.matches.iter().position(|&entry| entry == index)
        {
            self.scroll.scroll_to_item(position, ScrollStrategy::Top);
        }
    }

    fn selected_entry(&self) -> Option<&Entry> {
        self.snapshot.entries.get(self.selected?)
    }

    fn detail(&self) -> Option<String> {
        let entry = self.selected_entry()?;
        Some(entry.details(&date(entry)))
    }

    fn list_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        column()
            .id("orbita-logs-list")
            .track_focus(&self.list_focus)
            .tab_index(0)
            .on_key_down(cx.listener(|view, event: &gpui_kit::KeyDownEvent, _, cx| {
                if view.navigate(&event.keystroke.key, cx) {
                    cx.stop_propagation();
                }
            }))
            .size_full()
            .min_w_0()
            .border_1()
            .border_color(theme.border.rgb())
            .child(
                row()
                    .items_center()
                    .h(px(32.))
                    .flex_none()
                    .gap_2()
                    .px(spacing::S2)
                    .border_b_1()
                    .border_color(theme.border.rgb())
                    .child(text(TextRole::Label, "Horário").w(px(92.)).flex_none())
                    .child(text(TextRole::Label, "Tipo").w(px(92.)).flex_none())
                    .child(text(TextRole::Label, "Evento / operação").truncate()),
            )
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(if self.matches.is_empty() {
                        text(
                            TextRole::Body,
                            if self.loading {
                                "Carregando…"
                            } else {
                                "Nenhum registro encontrado."
                            },
                        )
                        .p(spacing::S3)
                        .into_any_element()
                    } else {
                        self.entry_list(cx).into_any_element()
                    }),
            )
    }

    fn detail_panel(detail: Option<String>) -> impl IntoElement {
        let theme = use_theme();
        let copy_enabled = detail.is_some();
        let html = as_plain_html(detail.as_deref().unwrap_or("Selecione um registro."));
        column()
            .size_full()
            .min_w_0()
            .border_1()
            .border_color(theme.border.rgb())
            .p(spacing::S3)
            .child(
                row()
                    .justify_between()
                    .items_center()
                    .child(text(TextRole::Label, "Detalhes"))
                    .child(
                        button("logs-copy")
                            .label("Copiar")
                            .small()
                            .ghost()
                            .disabled(!copy_enabled)
                            .on_click(move |_, _, cx| {
                                if let Some(detail) = &detail {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        detail.clone(),
                                    ));
                                }
                            }),
                    ),
            )
            .child(
                column()
                    .id("log-detail")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(TextView::html("selected-log", html).selectable(true)),
            )
    }
}

impl Render for LogsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        let detail = self.detail();
        let issues = self.snapshot.issues.first().cloned().or_else(|| {
            (self.snapshot.limited || self.snapshot.skipped > 0).then(|| {
                format!(
                    "Histórico limitado · {} linhas ignoradas",
                    self.snapshot.skipped
                )
            })
        });
        window_frame(
            column()
                .size_full()
                .min_h_0()
                .p(spacing::S4)
                .gap_3()
                .bg(theme.background.rgb())
                .text_color(theme.foreground.rgb())
                .child(
                    row()
                        .gap_2()
                        .items_center()
                        .child(input(&self.search, InputStyle::Default).flex_1())
                        .child(
                            button("logs-search")
                                .label("Buscar")
                                .secondary()
                                .on_click(cx.listener(|view, _, _, cx| view.apply_query(cx))),
                        )
                        .child(
                            button("logs-refresh")
                                .label("Atualizar")
                                .secondary()
                                .disabled(self.loading)
                                .on_click(cx.listener(|view, _, _, cx| view.reload(cx))),
                        )
                        .child(
                            button("logs-folder")
                                .label("Abrir pasta de logs")
                                .ghost()
                                .disabled(self.paths.is_empty())
                                .on_click(cx.listener(|view, _, _, cx| {
                                    if let Some(path) = view.paths.first() {
                                        cx.open_with_system(path);
                                    }
                                })),
                        ),
                )
                .child(
                    row().gap_1().children(
                        [
                            (Filter::All, "Todos"),
                            (Filter::Errors, "Erros"),
                            (Filter::Warnings, "Avisos"),
                            (Filter::Operations, "Operações"),
                        ]
                        .into_iter()
                        .map(|(filter, label)| {
                            button(label)
                                .label(label)
                                .small()
                                .ghost()
                                .selected(self.filter == filter)
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    view.filter = filter;
                                    view.refilter(cx);
                                }))
                        }),
                    ),
                )
                .children(issues.map(|message| text(TextRole::Metadata, message)))
                .child(text(
                    TextRole::Metadata,
                    format!(
                        "{} de {} registros · {} com erro",
                        self.matches.len(),
                        self.snapshot.entries.len(),
                        self.snapshot
                            .entries
                            .iter()
                            .filter(|entry| entry.is_error())
                            .count(),
                    ),
                ))
                .child(
                    column().flex_1().min_h_0().child(
                        h_resizable("logs-split")
                            .child(
                                resizable_panel()
                                    .size(px(426.))
                                    .size_range(px(320.)..gpui_kit::Pixels::MAX)
                                    .child(self.list_panel(cx)),
                            )
                            .child(
                                resizable_panel()
                                    .size_range(px(280.)..gpui_kit::Pixels::MAX)
                                    .child(Self::detail_panel(detail)),
                            ),
                    ),
                ),
        )
    }
}

fn date(entry: &Entry) -> String {
    let timestamp = jiff::Timestamp::from_nanosecond(entry.timestamp_ns as i128);
    timestamp
        .map(|value| {
            jiff::ZonedDateTime::new(value, jiff::tz::TimeZone::system())
                .strftime("%d/%m %H:%M:%S")
                .to_string()
        })
        .unwrap_or_default()
}

fn summary(entry: &Entry) -> String {
    let key = if entry.is_operation() { "name" } else { "body" };
    entry.record[key].as_str().unwrap_or("Evento").to_owned()
}

fn as_plain_html(value: &str) -> String {
    let escaped = value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!("<pre>{escaped}</pre>")
}
