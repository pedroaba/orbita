//! ClipX settings and its local navigation.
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
    components::{button, column, row},
    theme::spacing,
};
use gpui_kit::{
    App, Div,
    component::{Selectable, button::ButtonVariants},
    prelude::*,
};
use std::rc::Rc;

pub(super) fn render(settings: &SettingsState, handler: &OnAction, cx: &App) -> Div {
    let content = match settings.clipx_section {
        ClipXSection::List => list::render(settings, handler),
        ClipXSection::Window => window::render(settings, handler),
        ClipXSection::Shortcuts => shortcuts::render(),
        ClipXSection::Data => data::render(handler, cx),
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
