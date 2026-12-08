//! ClipX settings, with navigation kept above the scrolling section content.
mod data;
mod list;
mod shortcuts;
mod window;

use super::{
    SettingsState,
    actions::{OnAction, SettingsAction},
    navigation::ClipXSection,
};
use crate::{
    components::{TextRole, column, text},
    theme::spacing,
};
use gpui_kit::{
    App, Div,
    component::tab::{Tab, TabBar},
    prelude::*,
    px,
};
use std::rc::Rc;

pub(super) fn tabs(settings: &SettingsState, handler: &OnAction) -> TabBar {
    let handler = Rc::clone(handler);
    TabBar::new("clipx-settings-tabs")
        .underline()
        .w_full()
        .h(px(44.))
        .selected_index(settings.clipx_section as usize)
        .children(
            ClipXSection::ALL
                .into_iter()
                .map(|section| Tab::new().label(section.label())),
        )
        .on_click(move |&index, window, cx| {
            if let Some(section) = ClipXSection::ALL.get(index) {
                handler(SettingsAction::ClipXSection(*section), window, cx);
            }
        })
}
pub(super) fn render(settings: &SettingsState, handler: &OnAction, cx: &App) -> Div {
    let content = match settings.clipx_section {
        ClipXSection::List => list::render(settings, handler),
        ClipXSection::Window => window::render(settings, handler),
        ClipXSection::Shortcuts => shortcuts::render(settings, handler, cx),
        ClipXSection::Data => data::render(handler, cx),
    };
    column()
        .gap(spacing::S4)
        .child(
            column()
                .gap_1()
                .child(text(TextRole::CardTitle, settings.clipx_section.label()))
                .child(
                    text(TextRole::Body, settings.clipx_section.description()).text_size(px(12.)),
                ),
        )
        .child(content)
}
