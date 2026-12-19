use super::super::state::Provider;
use super::{Action, DrivesView};
use crate::{
    components::{TextRole, badge, column, row, text},
    state::use_theme,
    theme::RgbExt,
};
use gpui_kit::{
    Context, Div, Stateful,
    component::{Icon, button::ButtonVariants},
    prelude::*,
    px,
};

/// Provider status reflects the real account, including while browsing demo data.
impl DrivesView {
    pub(super) fn providers(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = use_theme();
        let connected = self.cloud.account.is_some();
        let busy = self.cloud.authenticating || self.cloud.restoring || self.cloud.disconnecting;
        let (status, status_icon) = if self.cloud.restoring {
            ("Restaurando conexão…", "arrow_sync.svg")
        } else if self.cloud.disconnecting {
            ("Desconectando…", "arrow_sync.svg")
        } else if self.cloud.authenticating {
            ("Aguardando autorização", "open.svg")
        } else if self.cloud.error.is_some() {
            ("Requer atenção", "info.svg")
        } else if connected {
            ("Conectado", "checkmark_circle.svg")
        } else {
            ("Não conectado", "plug_disconnected.svg")
        };
        let status_color = if self.cloud.error.is_some() {
            theme.error
        } else if connected && !busy {
            theme.accent
        } else {
            theme.muted_foreground
        };

        column()
            .id("providers-scroll")
            .flex_1().min_h_0().overflow_y_scroll()
            .p(px(32.)).gap(px(28.))
            .child(column().gap(px(6.))
                .child(text(TextRole::PageTitle, "Provedores").text_size(px(28.)).line_height(px(36.)))
                .child(text(TextRole::Body, "Gerencie suas contas de armazenamento e acesse seus arquivos no DriX.").whitespace_normal()))
            .child(row().flex_wrap().rounded(px(10.)).border_1().border_color(theme.border.rgb()).bg(theme.card.rgb())
                .child(Self::provider_summary("stack.svg", if connected { "1 conectado" } else { "Nenhum conectado" }, "Contas de armazenamento"))
                .child(Self::provider_summary("shield.svg", "Somente leitura", "Seus arquivos são preservados"))
                .child(Self::provider_summary("cloud.svg", "2 em breve", "Novas integrações")))
            .child(column().gap(px(14.))
                .child(Self::provider_heading(if connected { "Conectados" } else { "Disponível para conectar" }, "1"))
                .child(column().min_w_0().p(px(24.)).gap(px(20.)).rounded(px(10.))
                    .border_1().border_color(if connected { theme.primary } else { theme.border }.rgb()).bg(theme.card.rgb())
                    .child(row().flex_wrap().items_center().gap(px(16.))
                        .child(Self::provider_logo(Provider::OneDrive, 56.))
                        .child(column().flex_1().min_w(px(160.)).gap(px(4.))
                            .child(text(TextRole::SectionTitle, "OneDrive"))
                            .child(text(TextRole::Body, self.cloud.account.clone().unwrap_or_else(|| "Conta Microsoft pessoal".into())).whitespace_normal()))
                        .child(row().items_center().gap(px(6.)).px(px(10.)).py(px(5.)).rounded(px(16.)).bg(theme.background.rgb())
                            .child(Icon::default().path(status_icon).size(px(14.)).text_color(status_color.rgb()))
                            .child(text(TextRole::Metadata, status).text_color(status_color.rgb()))))
                    .child(text(TextRole::Body, if self.cloud.authenticating {
                        "Conclua a autorização da sua conta Microsoft no navegador. Você pode cancelar o login abaixo."
                    } else if connected {
                        "Acesse seus arquivos em um só lugar. As pastas são carregadas e indexadas conforme você navega."
                    } else {
                        "Conecte sua conta Microsoft para explorar os arquivos do OneDrive sem sair do DriX."
                    }).whitespace_normal())
                    .child(row().flex_wrap().items_center().gap(px(8.))
                        .when(connected, |el| el.child(self.action_button("provider-open-files", "Abrir arquivos", "open.svg", Action::OpenCloudFiles, cx).primary().h(px(34.)).px(px(12.))))
                        .child(self.action_button("provider-account", if self.cloud.authenticating {
                            "Cancelar login"
                        } else if self.cloud.disconnecting {
                            "Desconectando…"
                        } else if self.cloud.restoring {
                            "Restaurando…"
                        } else if connected {
                            "Desconectar"
                        } else {
                            "Conectar OneDrive"
                        }, if connected { "plug_disconnected.svg" } else { "cloud.svg" }, if self.cloud.authenticating {
                            Action::CancelLogin
                        } else if connected {
                            Action::Disconnect
                        } else {
                            Action::Connect
                        }, cx).h(px(34.)).px(px(12.))
                            .when(!connected && !busy, |button| button.primary())
                            .when(connected, |button| button.text_color(theme.error.rgb()))))
                    .child(row().flex_wrap().gap(px(20.)).pt(px(16.)).border_t_1().border_color(theme.border.rgb())
                        .child(Self::provider_detail("shield.svg", "Modo: somente leitura"))
                        .child(Self::provider_detail("folder.svg", "Pastas sob demanda")))))
            .child(column().gap(px(14.))
                .child(Self::provider_heading("Disponíveis em breve", "2"))
                .children([Provider::GoogleDrive, Provider::Dropbox].into_iter().enumerate().map(|(index, provider)| {
                    row().id(("upcoming-provider", index)).flex_wrap().items_center().gap(px(16.))
                        .p(px(20.)).rounded(px(10.)).border_1().border_color(theme.border.rgb())
                        .child(Self::provider_logo(provider, 44.))
                        .child(column().flex_1().min_w(px(180.)).gap(px(4.))
                            .child(text(TextRole::CardTitle, provider.label()).text_size(px(16.)))
                            .child(text(TextRole::Body, match provider {
                                Provider::GoogleDrive => "Seus arquivos do Google Drive, reunidos no DriX.",
                                _ => "Acesse também seus arquivos e pastas do Dropbox.",
                            }).whitespace_normal()))
                        .child(badge("Em breve"))
                })))
            .when(!self.explorer.demo, |el| el.child(row().flex_wrap().items_center().gap(px(12.))
                .child(text(TextRole::Body, "Conheça o DriX com arquivos de exemplo.").whitespace_normal())
                .child(self.action_button("providers-demo", "Explorar demonstração", "apps.svg", Action::Demo(true), cx).ghost())))
    }

    fn provider_heading(title: &'static str, count: &'static str) -> Div {
        row()
            .items_center()
            .gap(px(10.))
            .child(
                text(TextRole::SectionTitle, title)
                    .text_size(px(18.))
                    .line_height(px(24.)),
            )
            .child(badge(count))
    }

    fn provider_logo(provider: Provider, size: f32) -> Div {
        let theme = use_theme();
        column()
            .size(px(size))
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border.rgb())
            .bg(theme.background.rgb())
            .child(gpui_kit::img(provider.logo()).size(px(size * 0.65)))
    }

    fn provider_summary(icon: &'static str, title: &'static str, subtitle: &'static str) -> Div {
        let theme = use_theme();
        row()
            .flex_1()
            .min_w(px(200.))
            .items_center()
            .gap(px(12.))
            .p(px(18.))
            .child(
                column()
                    .size(px(36.))
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .bg(theme.brand.rgb())
                    .child(
                        Icon::default()
                            .path(icon)
                            .size(px(20.))
                            .text_color(theme.accent.rgb()),
                    ),
            )
            .child(
                column()
                    .min_w_0()
                    .gap(px(2.))
                    .child(text(TextRole::Label, title))
                    .child(text(TextRole::Metadata, subtitle).whitespace_normal()),
            )
    }

    fn provider_detail(icon: &'static str, label: &'static str) -> Div {
        let theme = use_theme();
        row()
            .items_center()
            .gap(px(8.))
            .child(
                Icon::default()
                    .path(icon)
                    .size(px(16.))
                    .text_color(theme.muted_foreground.rgb()),
            )
            .child(text(TextRole::Metadata, label))
    }
}
