use std::rc::Rc;

use gpui_kit::{
    App, Window,
    component::{Icon, Selectable, button::ButtonVariants},
    div, img,
    prelude::*,
    px,
};

use crate::{
    assets::sidebar_logo,
    components::{IconName, TextRole, button, column, divider, nav_item, row, text},
    screens::SettingsSection,
    state::{RouteEnum, use_theme},
    theme::{BAR_HEIGHT, BODY_SIZE, RgbExt, SIDEBAR_WIDTH, spacing},
};

pub fn sidebar_component(
    current_route: RouteEnum,
    scale_factor: f32,
    on_navigate: impl Fn(&RouteEnum, &mut Window, &mut App) + 'static,
    section: Option<SettingsSection>,
    on_section: impl Fn(&SettingsSection, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_navigate = Rc::new(on_navigate);
    let on_section = Rc::new(on_section);
    let on_home = Rc::clone(&on_navigate);
    let on_apps = Rc::clone(&on_navigate);
    let theme = use_theme();

    let navigation = column()
        .id("orbita-navigation")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pt(BAR_HEIGHT)
        .px(spacing::S3)
        .gap(spacing::S1_5)
        .child(
            row()
                .items_center()
                .gap_2()
                .px(spacing::S2)
                .pb(spacing::S2)
                .child(img(sidebar_logo(scale_factor)).size(px(26.0)))
                .child(text(TextRole::Label, "Órbita")),
        )
        .child(nav_item(
            "Início",
            IconName::Home,
            RouteEnum::Home,
            current_route == RouteEnum::Home,
            move |_, window, cx| on_home(&RouteEnum::Home, window, cx),
        ))
        .child(nav_item(
            "Apps",
            IconName::Apps,
            RouteEnum::Apps,
            current_route == RouteEnum::Apps,
            move |_, window, cx| on_apps(&RouteEnum::Apps, window, cx),
        ))
        .child(nav_item(
            "Configurações",
            IconName::Settings,
            RouteEnum::Settings,
            current_route == RouteEnum::Settings,
            move |_, window, cx| on_navigate(&RouteEnum::Settings, window, cx),
        ))
        .when_some(section, |navigation, selected| {
            navigation.child(column().pl(spacing::S3).gap_1().children(
                SettingsSection::ALL.into_iter().map(|section| {
                    let handler = Rc::clone(&on_section);
                    button(("settings-nav", section as usize))
                        .ghost()
                        .selected(selected == section)
                        .w_full()
                        .h(px(32.))
                        .py_0()
                        .px(spacing::S2)
                        .accessibility_label(section.label())
                        .when(selected == section, |item| item.bg(theme.hover.rgb()))
                        .child(
                            row()
                                .w_full()
                                .items_center()
                                .gap(spacing::S2)
                                .child(
                                    Icon::default()
                                        .path(section.icon())
                                        .size(px(16.))
                                        .text_color(theme.muted_foreground.rgb()),
                                )
                                .child(
                                    text(TextRole::SmallLabel, section.label()).text_color(
                                        if selected == section {
                                            theme.foreground
                                        } else {
                                            theme.muted_foreground
                                        }
                                        .rgb(),
                                    ),
                                ),
                        )
                        .on_click(move |_, window, cx| handler(&section, window, cx))
                }),
            ))
        });

    let footer = div()
        .pt(spacing::S2)
        .px(spacing::S3)
        .border_color(theme.border.rgb())
        .child(
            row()
                .justify_between()
                .child(text(TextRole::SmallLabel, "Versão"))
                .child(text(TextRole::Monospace, env!("CARGO_PKG_VERSION"))),
        )
        .child(text(TextRole::Metadata, "Licença MIT").mt(spacing::S1));

    column()
        .w(SIDEBAR_WIDTH)
        .flex_none()
        .min_h_0()
        .bg(theme.sidebar.rgb())
        .border_r_1()
        .border_color(theme.border.rgb())
        .text_color(theme.foreground.rgb())
        .text_size(BODY_SIZE)
        .pb(spacing::S4)
        .child(navigation)
        .child(divider())
        .child(footer)
}
