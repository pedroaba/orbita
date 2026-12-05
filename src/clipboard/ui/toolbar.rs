use gpui::{Context, Div, prelude::*, px};
use gpui::{
    base::FocusableExt,
    component::{
        Disableable, Sizable,
        button::{Button, ButtonVariants},
        input::Input,
    },
};

use crate::{
    components::{IconName, TextRole, icon, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

use super::super::{ClipboardHistory, event::ClipboardEvent};
use super::ClipboardView;

impl ClipboardView {
    pub(super) fn render_search(&self, _cx: &mut Context<Self>) -> Div {
        let theme = use_theme();

        row()
            .flex_none()
            .items_center()
            .px(spacing::S5)
            .py(spacing::S4)
            .gap(spacing::S3)
            .border_b_1()
            .border_color(theme.border.rgb())
            .child(
                icon(IconName::Search)
                    .size_5()
                    .pr(spacing::S1)
                    .text_color(theme.muted_foreground.rgb()),
            )
            .child(
                Input::new(&self.search)
                    .id("clipx-search")
                    .cleanable(true)
                    .border_0()
                    .focus_bordered(false)
                    .focus_ring(false)
                    .bg(theme.background.rgb()),
            )
    }

    pub(super) fn render_feedback(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let history = cx.global::<ClipboardHistory>();
        let message = self
            .feedback
            .clone()
            .or_else(|| history.error.clone())
            .or_else(|| history.shortcut_error.clone());
        let has_error = history.error.is_some();
        let has_message = message.is_some();
        let can_undo = history.deleted.is_some();

        row()
            .flex_none()
            .items_center()
            .gap(spacing::S3)
            .when(message.is_some() || can_undo, |row| {
                row.px(spacing::S5)
                    .py(spacing::S2)
                    .bg(theme.card.rgb())
                    .border_b_1()
                    .border_color(theme.border.rgb())
            })
            .children(message.map(|message| {
                text(TextRole::Body, message)
                    .flex_1()
                    .text_color(theme.error.rgb())
            }))
            .when(has_error, |row| {
                row.child(
                    Button::new("retry-clipx")
                        .ghost()
                        .small()
                        .label("Tentar novamente")
                        .tab_index(0)
                        .on_click(
                            cx.listener(|view, _, _, cx| view.command(ClipboardEvent::Reload, cx)),
                        ),
                )
            })
            .when(can_undo, |row| {
                row.when(!has_message, |row| {
                    row.child(text(TextRole::Body, "Item excluído.").flex_1())
                })
                .child(
                    Button::new("undo-clipx-delete")
                        .ghost()
                        .small()
                        .label("Desfazer exclusão")
                        .tab_index(0)
                        .on_click(cx.listener(|view, _, _, cx| view.undo_delete(cx))),
                )
            })
    }

    pub(super) fn render_footer(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let selected = self.selected_item();
        let disabled = selected.is_none();
        let pinned = selected.is_some_and(|item| item.is_pinned);
        let can_paste = self.target.is_some();

        row()
            .h(px(60.))
            .flex_none()
            .items_center()
            .gap(spacing::S2)
            .px(spacing::S5)
            .border_t_1()
            .border_color(theme.border.rgb())
            .child(text(TextRole::Metadata, "↑ ↓ selecionar · Esc fechar").flex_1())
            .child(
                Button::new("pin-clipx")
                    .ghost()
                    .small()
                    .label(if pinned { "Desafixar" } else { "Fixar" })
                    .disabled(disabled)
                    .tooltip("Fixar ou desafixar · ⌘P")
                    .tab_index(0)
                    .on_click(cx.listener(|view, _, _, cx| view.toggle_pin(cx))),
            )
            .child(
                Button::new("delete-clipx")
                    .ghost()
                    .small()
                    .label("Excluir")
                    .disabled(disabled)
                    .tooltip("Excluir item · ⌘D")
                    .tab_index(0)
                    .on_click(cx.listener(|view, _, _, cx| view.delete(cx))),
            )
            .when(can_paste, |row| {
                row.child(
                    Button::new("copy-only-clipx")
                        .secondary()
                        .small()
                        .label("Copiar")
                        .disabled(disabled)
                        .tooltip("Copiar apenas · ⌘Enter")
                        .tab_index(0)
                        .on_click(cx.listener(|view, _, window, cx| view.copy(false, window, cx))),
                )
            })
            .child(
                Button::new("copy-clipx")
                    .primary()
                    .small()
                    .label(if can_paste {
                        "Copiar e colar  ↵"
                    } else {
                        "Copiar  ↵"
                    })
                    .disabled(disabled)
                    .tab_index(0)
                    .on_click(
                        cx.listener(move |view, _, window, cx| view.copy(can_paste, window, cx)),
                    ),
            )
    }
}
