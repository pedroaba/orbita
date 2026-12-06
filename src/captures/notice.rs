use gpui_kit::App;

pub(super) fn show(title: &str, detail: &str, cx: &mut App) {
    if let Err(error) = crate::components::show_notice(title.to_owned(), detail.to_owned(), cx) {
        eprintln!("Não foi possível abrir o aviso do RSX: {error}");
        super::update_activation_policy(cx);
    }
}
