use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, img, prelude::*, px, size,
};

use crate::assets::ORBITA_LOGO;
use crate::components::{TextRole, column, row, text};
use crate::state::use_theme;
use crate::theme::{self, RgbExt};

pub(crate) fn open(cx: &mut App) {
    if let Some(about) = cx
        .windows()
        .iter()
        .find_map(|window| window.downcast::<AboutView>())
    {
        let _ = about.update(cx, |_, window, _| window.activate_window());
        return;
    }

    let bounds = Bounds::centered(None, size(px(420.0), px(296.0)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        is_resizable: false,
        is_minimizable: false,
        titlebar: Some(gpui::TitlebarOptions {
            title: Some("Sobre o Órbita".into()),
            appears_transparent: true,
            ..Default::default()
        }),
        ..Default::default()
    };

    if let Err(error) = cx.open_window(options, |_, cx| cx.new(|_| AboutView)) {
        eprintln!("Não foi possível abrir Sobre o Órbita: {error}");
    }
}

struct AboutView;

impl Render for AboutView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();

        column()
            .size_full()
            .px(px(24.0))
            .pt(px(36.0))
            .pb(px(16.0))
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(theme::BODY_SIZE)
            .child(
                column()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_center()
                    .child(img(ORBITA_LOGO).size(px(56.0)))
                    .child(
                        div()
                            .text_size(px(22.0))
                            .font_weight(theme::typography_tokens::SEMIBOLD)
                            .child("Órbita"),
                    )
                    .child(div().max_w(px(310.0)).child(
                        "Captura de tela, histórico da área de transferência e arquivos na nuvem em um só lugar.",
                    ))
                    .child(
                        div()
                            .text_color(theme.muted_foreground.rgb())
                            .child(concat!("Versão ", env!("CARGO_PKG_VERSION"))),
                    ),
            )
            .child(
                row()
                    .id("close-about")
                    .items_center()
                    .justify_center()
                    .h(theme::CONTROL_HEIGHT)
                    .rounded(theme::CONTROL_RADIUS)
                    .bg(theme.card.rgb())
                    .hover(|style| style.bg(theme.hover.rgb()))
                    .on_click(|_, window, _| window.remove_window())
                    .child(text(TextRole::SmallLabel, "Fechar")),
            )
    }
}
