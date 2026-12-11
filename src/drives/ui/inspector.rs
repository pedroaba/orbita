use super::super::state::{Item, Provider};
use super::{Action, DrivesView};
use crate::{
    components::{TextRole, column, row, text},
    state::{ThemeEnum, ThemeState, use_theme},
    theme::RgbExt,
};
use gpui_kit::{
    Context, Div, ObjectFit, StyledImage,
    component::{Icon, button::ButtonVariants},
    img,
    prelude::*,
    px,
};

impl DrivesView {
    pub(super) fn inspector(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let Some(item) = self.explorer.selected_item() else {
            return column();
        };
        let glyph = if item.directory {
            "folder.svg"
        } else {
            "document.svg"
        };
        let background = match ThemeState::current() {
            ThemeEnum::Light => "images/drix-details-light.svg",
            ThemeEnum::Dark => "images/drix-details-dark.svg",
        };
        let copied = self.copied_link == Some(item.id);
        column()
            .w(px(width))
            .flex_none()
            .h_full()
            .min_h_0()
            .border_l_1()
            .border_color(theme.border.rgb())
            .bg(theme.sidebar.rgb())
            .child(
                row()
                    .h(px(48.))
                    .flex_none()
                    .items_center()
                    .px(px(18.))
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border.rgb())
                    .child(text(TextRole::SmallLabel, "Detalhes"))
                    .child(
                        self.action_button(
                            "close-details",
                            "",
                            "dismiss.svg",
                            Action::CloseDetails,
                            cx,
                        )
                        .ghost()
                        .accessibility_label("Fechar detalhes"),
                    ),
            )
            .child(
                column()
                    .id("inspector-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(18.))
                    .gap(px(18.))
                    .child(
                        column()
                            .relative()
                            .w_full()
                            .h(px((width - 36.) * 0.58))
                            .flex_none()
                            .rounded(px(10.))
                            .overflow_hidden()
                            .border_1()
                            .border_color(theme.input_border.rgb())
                            .items_center()
                            .justify_center()
                            .bg(theme.brand.rgb())
                            .child(
                                img(background)
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .object_fit(ObjectFit::Fill),
                            )
                            .child(column().relative().items_center().justify_center().child(
                                if let Some(asset) = file_art(item) {
                                    img(asset).size(px(88.)).into_any_element()
                                } else {
                                    Icon::default()
                                        .path(glyph)
                                        .size(px(if item.directory { 88. } else { 72. }))
                                        .text_color(theme.accent.rgb())
                                        .into_any_element()
                                },
                            ))
                            .when_some(
                                self.media_preview(item, ObjectFit::Contain),
                                |el, preview| {
                                    el.child(
                                        column().absolute().inset_0().size_full().child(preview),
                                    )
                                },
                            ),
                    )
                    .child(
                        row()
                            .items_start()
                            .gap(px(12.))
                            .min_w_0()
                            .child(
                                Icon::default()
                                    .path(glyph)
                                    .size(px(28.))
                                    .flex_none()
                                    .mt(px(3.))
                                    .text_color(theme.accent.rgb()),
                            )
                            .child(
                                column()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(4.))
                                    .child(
                                        text(TextRole::CardTitle, item.name.clone())
                                            .text_size(px(18.))
                                            .line_height(px(24.))
                                            .whitespace_normal(),
                                    )
                                    .child(text(TextRole::Body, item.kind())),
                            ),
                    )
                    .child(
                        row()
                            .w_full()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(
                                self.action_button_aligned(
                                    "share-item",
                                    if copied {
                                        "Link copiado"
                                    } else {
                                        "Compartilhar"
                                    },
                                    if copied { "checkmark.svg" } else { "share.svg" },
                                    Action::CopyLink(item.id),
                                    true,
                                    cx,
                                )
                                .flex_1()
                                .min_w(px(122.))
                                .h(px(36.))
                                .text_size(px(12.))
                                .accessibility_label("Compartilhar: copiar link do item"),
                            )
                            .child(
                                self.action_button_aligned(
                                    "open-provider",
                                    "Abrir no provedor",
                                    "cloud.svg",
                                    Action::OpenProvider(item.id),
                                    true,
                                    cx,
                                )
                                .flex_1()
                                .min_w(px(150.))
                                .h(px(36.))
                                .text_size(px(12.)),
                            ),
                    )
                    .when(self.preview_failed(item.id), |el| {
                        el.child(self.action_button(
                            "retry-preview",
                            "Recarregar prévia",
                            "arrow_sync.svg",
                            Action::RetryPreview(item.id),
                            cx,
                        ))
                    })
                    .when(copied, |el| {
                        el.child(
                            text(
                                TextRole::Metadata,
                                "Link copiado. O acesso segue as permissões do OneDrive.",
                            )
                            .whitespace_normal(),
                        )
                    })
                    .when(self.explorer.demo, |el| {
                        el.child(
                            text(
                                TextRole::Metadata,
                                "Demonstração · links indisponíveis para itens fictícios.",
                            )
                            .whitespace_normal(),
                        )
                    })
                    .child(
                        column()
                            .border_t_1()
                            .border_color(theme.border.rgb())
                            .pt(px(18.))
                            .child(text(TextRole::SmallLabel, "Propriedades").mb(px(12.)))
                            .children(
                                [
                                    ("Provedor", item.provider.label().to_owned()),
                                    ("Localização", self.explorer.location(item)),
                                    ("Modificado", item.detailed_date()),
                                    ("Tamanho", item.size()),
                                ]
                                .into_iter()
                                .enumerate()
                                .map(|(index, (label, value))| {
                                    row()
                                        .id(("detail-property", index))
                                        .w_full()
                                        .min_w_0()
                                        .items_start()
                                        .gap(px(12.))
                                        .py(px(10.))
                                        .when(index < 3, |el| {
                                            el.border_b_1().border_color(theme.border.rgb())
                                        })
                                        .child(text(TextRole::Body, label).w(px(86.)).flex_none())
                                        .child(
                                            row()
                                                .flex_1()
                                                .min_w_0()
                                                .items_start()
                                                .gap(px(6.))
                                                .when(
                                                    index == 0
                                                        && item.provider == Provider::OneDrive,
                                                    |el| {
                                                        el.child(
                                                            img("provider-icons/onedrive.svg")
                                                                .size(px(16.))
                                                                .flex_none()
                                                                .mt(px(1.)),
                                                        )
                                                    },
                                                )
                                                .child(
                                                    text(TextRole::SmallLabel, value)
                                                        .flex_1()
                                                        .min_w_0()
                                                        .font_weight(gpui_kit::FontWeight::NORMAL)
                                                        .whitespace_normal(),
                                                ),
                                        )
                                }),
                            ),
                    )
                    .when(self.explorer.demo, |el| {
                        el.child(
                            self.action_button(
                                "favorite",
                                if item.favorite {
                                    "Remover dos favoritos"
                                } else {
                                    "Adicionar aos favoritos"
                                },
                                "star.svg",
                                Action::Favorite,
                                cx,
                            )
                            .w_full(),
                        )
                    }),
            )
    }
}

pub(super) fn file_art(item: &Item) -> Option<&'static str> {
    if item.directory {
        return None;
    }
    match item
        .name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "pdf" => Some("file-icons/pdf.svg"),
        "doc" | "docx" => Some("file-icons/docx.svg"),
        "xls" | "xlsx" | "csv" => Some("file-icons/xlsx.svg"),
        "zip" | "rar" | "7z" | "gz" => Some("file-icons/zip.svg"),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "heic" => Some("file-icons/photo.svg"),
        "mp4" | "mov" | "mkv" | "webm" => Some("file-icons/video.svg"),
        "txt" | "md" | "log" => Some("file-icons/txt.svg"),
        _ => None,
    }
}
