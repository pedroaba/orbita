mod filter;
mod list;
mod preview;
mod toolbar;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{
    Context, Entity, Focusable, Global, KeyDownEvent, Render, ScrollStrategy,
    UniformListScrollHandle, Window, prelude::*,
};

use crate::{
    clipx_shortcuts::{ClipXShortcuts, ShortcutAction},
    components::column,
    preferences::Preferences,
    state::use_theme,
    theme::{CARD_RADIUS, RgbExt},
};

use super::{
    ClipboardHistory,
    event::ClipboardEvent,
    item::ClipItem,
    paste::{self, PasteTarget},
};
use filter::Filter;

#[derive(Clone, Default)]
pub(super) struct SearchSession {
    query: String,
    filter: Filter,
    selected: Option<i64>,
}

impl Global for SearchSession {}

pub(super) struct ClipboardView {
    search: Entity<InputState>,
    query: String,
    filter: Filter,
    items: Vec<ClipItem>,
    selected: Option<i64>,
    scroll: UniformListScrollHandle,
    target: Option<PasteTarget>,
    feedback: Option<String>,
    preview_formatted: bool,
    preview_wrap: bool,
    preview_expanded: bool,
    preview_cache: Option<preview::PreviewContent>,
    preview_copied: Option<i64>,
}

impl ClipboardView {
    pub(super) fn new(
        target: Option<PasteTarget>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let session = if cx.global::<Preferences>().keep_search {
            cx.global::<SearchSession>().clone()
        } else {
            SearchSession::default()
        };
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Pesquisar histórico…")
                .default_value(session.query.clone())
        });

        let focus = search.read(cx).focus_handle(cx);

        window.focus(&focus, cx);
        search.update(cx, |input, cx| input.select_all(window, cx));

        cx.subscribe(&search, |view, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                view.query = view.search.read(cx).value().to_string();
                view.selected = None;
                view.refresh(cx);
                view.scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
        })
        .detach();

        cx.observe_global::<ClipboardHistory>(|view, cx| view.refresh(cx))
            .detach();

        cx.observe_global::<Preferences>(|view, cx| {
            view.preview_cache = None;
            cx.notify();
        })
        .detach();

        cx.observe_window_activation(window, |_, window, cx| {
            if !window.is_window_active() && cx.global::<Preferences>().hide_on_blur {
                window.defer(cx, |window, cx| {
                    if !window.is_window_active() && cx.global::<Preferences>().hide_on_blur {
                        window.remove_window();
                    }
                });
            }
        })
        .detach();

        let mut view = Self {
            search,
            query: session.query,
            filter: session.filter,
            items: Vec::new(),
            selected: session.selected,
            scroll: UniformListScrollHandle::new(),
            target,
            feedback: None,
            preview_formatted: true,
            preview_wrap: false,
            preview_expanded: false,
            preview_cache: None,
            preview_copied: None,
        };

        view.refresh(cx);

        view
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let previous_index = self
            .items
            .iter()
            .position(|item| Some(item.id) == self.selected)
            .unwrap_or(0);
        let query = self.query.trim().to_lowercase();

        self.items = cx
            .global::<ClipboardHistory>()
            .items()
            .iter()
            .filter(|item| self.filter.matches(item, &query))
            .cloned()
            .collect();

        self.selected = filter::reconcile_selection(&self.items, self.selected, previous_index);

        cx.set_global(SearchSession {
            query: self.query.clone(),
            filter: self.filter,
            selected: self.selected,
        });

        cx.notify();
    }

    fn selected_item(&self) -> Option<&ClipItem> {
        self.items
            .iter()
            .find(|item| Some(item.id) == self.selected)
    }

    fn select(&mut self, id: i64, cx: &mut Context<Self>) {
        self.selected = Some(id);
        cx.global_mut::<SearchSession>().selected = self.selected;
        self.feedback = None;
        self.preview_copied = None;
        cx.notify();
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let index = self
            .items
            .iter()
            .position(|item| Some(item.id) == self.selected)
            .unwrap_or(0);
        let next = index
            .saturating_add_signed(delta)
            .min(self.items.len().saturating_sub(1));

        if let Some(item) = self.items.get(next) {
            self.selected = Some(item.id);
            cx.global_mut::<SearchSession>().selected = self.selected;
            self.scroll.scroll_to_item(next, ScrollStrategy::Center);
            cx.notify();
        }
    }

    fn command(&mut self, event: ClipboardEvent, cx: &mut Context<Self>) {
        self.feedback = super::send(event, cx).err();
        cx.notify();
    }

    fn toggle_pin(&mut self, cx: &mut Context<Self>) {
        if let Some(item) = self.selected_item() {
            self.command(ClipboardEvent::TogglePin(item.id), cx);
        }
    }

    fn delete(&mut self, cx: &mut Context<Self>) {
        if let Some(item) = self.selected_item().cloned() {
            self.command(ClipboardEvent::Delete(item), cx);
        }
    }

    fn undo_delete(&mut self, cx: &mut Context<Self>) {
        if let Some(item) = cx.global::<ClipboardHistory>().deleted.clone() {
            self.command(ClipboardEvent::Restore(item), cx);
        }
    }

    fn copy(&mut self, should_paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.selected_item().cloned() else {
            return;
        };

        if let Err(error) = paste::copy_text(&item.content) {
            self.feedback = Some(error);
            cx.notify();
            return;
        }

        if let Err(error) = super::send(ClipboardEvent::Touch(item.id), cx) {
            self.feedback = Some(format!("Texto copiado. {error}"));
            cx.notify();
            return;
        }

        if should_paste {
            if let Some(target) = &self.target {
                if let Err(error) = target.check() {
                    self.feedback = Some(error);
                    cx.notify();
                    return;
                }
            }
        }

        window.remove_window();

        if should_paste {
            if let Some(target) = self.target.take() {
                target.paste(cx);
            }
        }
    }

    fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let action = cx.global::<ClipXShortcuts>().action_for(&event.keystroke);
        match action {
            Some(ShortcutAction::Close) if self.preview_expanded => {
                self.preview_expanded = false;
                cx.notify();
            }
            Some(ShortcutAction::Close) => window.remove_window(),
            Some(ShortcutAction::Previous) => self.move_selection(-1, cx),
            Some(ShortcutAction::Next) => self.move_selection(1, cx),
            Some(ShortcutAction::CopyPaste)
                if event.keystroke.key == "enter"
                    && !event.keystroke.modifiers.platform
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.alt
                    && !event.keystroke.modifiers.shift
                    && !self
                        .search
                        .read(cx)
                        .focus_handle(cx)
                        .contains_focused(window, cx) =>
            {
                return false;
            }
            Some(ShortcutAction::CopyPaste) => self.copy(true, window, cx),
            Some(ShortcutAction::Copy) => self.copy(false, window, cx),
            Some(ShortcutAction::Pin) => self.toggle_pin(cx),
            Some(ShortcutAction::Delete) => self.delete(cx),
            Some(ShortcutAction::FocusSearch) => {
                let focus = self.search.read(cx).focus_handle(cx);
                window.focus(&focus, cx);
            }
            Some(ShortcutAction::NextFilter) => {
                self.filter = self.filter.next();
                self.selected = None;
                self.refresh(cx);
            }
            _ => return false,
        }

        true
    }
}

impl Render for ClipboardView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();

        column()
            .id("clipx-window")
            .size_full()
            .overflow_hidden()
            .rounded(CARD_RADIUS)
            .border_1()
            .border_color(theme.border.rgb())
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .capture_key_down(cx.listener(|view, event, window, cx| {
                if view.handle_key(event, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(self.render_search(cx))
            .child(self.render_feedback(cx))
            .child(column().flex_1().min_h_0().overflow_hidden().child(
                if !cx.global::<Preferences>().show_preview {
                    self.render_list(cx).into_any_element()
                } else if self.preview_expanded {
                    self.render_preview(cx).into_any_element()
                } else {
                    h_resizable("clipx-panels")
                        .child(
                            resizable_panel()
                                .size(gpui_kit::px(340.))
                                .size_range(gpui_kit::px(270.)..gpui_kit::px(900.))
                                .child(self.render_list(cx)),
                        )
                        .child(
                            resizable_panel()
                                .size_range(gpui_kit::px(270.)..gpui_kit::px(2400.))
                                .child(self.render_preview(cx)),
                        )
                        .into_any_element()
                },
            ))
            .child(self.render_footer(cx))
    }
}
