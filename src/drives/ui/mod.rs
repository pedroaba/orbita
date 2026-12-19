mod chrome;
mod cloud;
mod dialogs;
mod inspector;
mod preview;
mod providers;
mod results;

use super::state::{Dialog, Explorer, Filters, ItemType, Provider, Scenario, Section, SortOrder};
use crate::{
    components::{column, row, small_button},
    state::use_theme,
    theme::RgbExt,
};
use gpui_kit::{
    Context, Entity, FocusHandle, Focusable, KeyDownEvent, Render, ScrollStrategy,
    UniformListScrollHandle, Window,
    component::{
        Disableable,
        button::{Button, ButtonVariant, ButtonVariants},
        input::{InputEvent, InputState},
    },
    prelude::*,
    px,
};

#[derive(Clone)]
enum Action {
    RetryPreview(u64),
    OpenProvider(u64),
    OpenCloudFiles,
    CopyLink(u64),
    Connect,
    CancelLogin,
    Disconnect,
    RefreshCloud,
    MoreCloud,
    Navigate(Section),
    Demo(bool),
    Select(u64),
    Open(u64),
    Root,
    CloseDetails,
    SearchOpen(u64),
    Cards(bool),
    Dialog(Dialog),
    Dismiss,
    ApplySearch,
    ClearSearch,
    Favorite,
    Kind(ItemType),
    Provider(Option<Provider>),
    Sort(SortOrder),
    CurrentSection,
    ClearFilters,
    CreateFolder,
    Unavailable(&'static str),
    Scenario(Scenario),
}

pub(super) struct DrivesView {
    explorer: Explorer,
    cloud: cloud::Cloud,
    copied_link: Option<u64>,
    previews: preview::Previews,
    results: Vec<super::state::Item>,
    search: Entity<InputState>,
    folder_name: Entity<InputState>,
    focus: FocusHandle,
    results_focus: FocusHandle,
    dialog_focus: FocusHandle,
    accept_focus: FocusHandle,
    cancel_focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    filter_focus: Vec<FocusHandle>,
    dialog: Option<Dialog>,
    notice: String,
    folder_error: Option<String>,
    scroll: UniformListScrollHandle,
    columns: usize,
}
impl DrivesView {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Pesquisar arquivos e pastas…"));
        let folder_name = cx.new(|cx| InputState::new(window, cx).placeholder("Nome da pasta"));
        cx.subscribe(&search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&folder_name, |view, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                view.folder_error = None;
                cx.notify();
            }
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut view = Self {
            cloud: cloud::Cloud::default(),
            copied_link: None,
            previews: preview::Previews::default(),
            explorer: Explorer::default(),
            results: Vec::new(),
            search,
            folder_name,
            focus,
            results_focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle(),
            accept_focus: cx.focus_handle(),
            cancel_focus: cx.focus_handle(),
            previous_focus: None,
            filter_focus: (0..18).map(|_| cx.focus_handle()).collect(),
            dialog: None,
            notice: String::new(),
            folder_error: None,
            scroll: UniformListScrollHandle::new(),
            columns: 2,
        };
        if let Some(service) = cx
            .try_global::<super::onedrive::CloudService>()
            .map(|global| global.service.clone())
        {
            cx.on_release(move |view, _| {
                if view.cloud.authenticating {
                    service.cancel_login();
                }
            })
            .detach();
        }
        view.restore_cloud(cx);
        view
    }
    fn global_loading(&self) -> bool {
        self.cloud.loading || (self.explorer.demo && self.explorer.scenario == Scenario::Loading)
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.results = self.explorer.results();
        if self
            .explorer
            .selected
            .is_some_and(|id| !self.results.iter().any(|item| item.id == id))
        {
            self.explorer.selected = None;
        }
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }
    fn show_dialog(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        self.previous_focus = window.focused(cx);
        self.dialog = Some(dialog);
        self.folder_error = None;
        let focus = match dialog {
            Dialog::Search => {
                self.search.update(cx, |input, cx| {
                    input.set_value(self.explorer.query.clone(), window, cx)
                });
                self.search.read(cx).focus_handle(cx)
            }
            Dialog::Folder => {
                self.folder_name
                    .update(cx, |input, cx| input.set_value("", window, cx));
                self.folder_name.read(cx).focus_handle(cx)
            }
            _ => self.dialog_focus.clone(),
        };
        window.focus(&focus, cx);
    }
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = None;
        let focus = self
            .previous_focus
            .take()
            .unwrap_or_else(|| self.focus.clone());
        window.focus(&focus, cx);
    }
    fn act(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if self.global_loading()
            && matches!(
                action,
                Action::Select(_) | Action::Open(_) | Action::SearchOpen(_)
            )
        {
            return;
        }
        match action {
            Action::RetryPreview(id) => {
                self.previews.remove(id);
                cx.notify();
                return;
            }
            Action::OpenCloudFiles => {
                if self.cloud.account.is_none() || self.cloud.disconnecting {
                    return;
                }
                self.stop_listing();
                self.previews.clear();
                self.explorer.reset(false);
                self.explorer.navigate(Section::OneDrive);
                self.restore_cached_items();
            }
            Action::OpenProvider(id) => {
                self.open_cloud_file(id, cx);
                return;
            }
            Action::CopyLink(id) => {
                if let Some(url) = self.cloud_item_url(id) {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(url));
                    self.copied_link = Some(id);
                    cx.notify();
                }
                return;
            }
            Action::Connect => {
                self.connect_cloud(cx);
                return;
            }
            Action::CancelLogin => {
                self.cancel_cloud(cx);
                return;
            }
            Action::Disconnect => {
                self.disconnect_cloud(cx);
                return;
            }
            Action::RefreshCloud => {
                self.load_cloud(false, true, cx);
                return;
            }
            Action::MoreCloud => {
                self.load_cloud(true, false, cx);
                return;
            }
            Action::Navigate(section) => {
                if !self.explorer.demo && matches!(section, Section::Favorites | Section::Trash) {
                    self.notice =
                        "Esta seção ainda não está disponível para a conta conectada.".into();
                    self.show_dialog(Dialog::Notice, window, cx);
                    cx.notify();
                    return;
                }
                self.stop_listing();
                self.explorer.navigate(section);
            }
            Action::Demo(demo) => {
                self.previews.clear();
                if self.cloud.authenticating || self.cloud.restoring || self.cloud.disconnecting {
                    return;
                }
                self.stop_listing();
                self.explorer.reset(demo);
                self.restore_cached_items();
            }
            Action::Select(id) => {
                self.copied_link = None;
                self.explorer.selected = Some(id);
                window.focus(&self.results_focus, cx);
                cx.notify();
                return;
            }
            Action::Open(id) => {
                if !self.explorer.demo
                    && self
                        .explorer
                        .items
                        .iter()
                        .any(|item| item.id == id && !item.directory)
                {
                    self.open_cloud_file(id, cx);
                    return;
                }
                self.stop_listing();
                self.explorer.open(id);
            }
            Action::SearchOpen(id) => {
                self.stop_listing();
                self.explorer.navigate(Section::All);
                if let Some(item) = self.explorer.items.iter().find(|item| item.id == id) {
                    self.explorer.folder = item.parent;
                }
                if !self.explorer.demo
                    && self
                        .explorer
                        .items
                        .iter()
                        .any(|item| item.id == id && !item.directory)
                {
                    self.open_cloud_file(id, cx);
                } else {
                    self.stop_listing();
                    self.explorer.open(id);
                }
                self.dismiss(window, cx);
            }
            Action::Root => {
                self.stop_listing();
                self.explorer.folder = None;
                self.explorer.selected = None;
                self.explorer.query.clear();
            }
            Action::CloseDetails => self.explorer.selected = None,
            Action::Cards(cards) => {
                self.explorer.cards = cards;
                cx.notify();
                return;
            }
            Action::Dialog(dialog) => {
                self.show_dialog(dialog, window, cx);
                cx.notify();
                return;
            }
            Action::Dismiss => {
                self.dismiss(window, cx);
                cx.notify();
                return;
            }
            Action::ApplySearch => {
                if matches!(self.explorer.section, Section::Providers | Section::Trash) {
                    self.explorer.navigate(Section::All);
                }
                self.explorer.query = self.search.read(cx).value().trim().to_owned();
                self.explorer.selected = None;
                self.dismiss(window, cx);
            }
            Action::ClearSearch => self.explorer.query.clear(),
            Action::Favorite => {
                if self.explorer.demo
                    && let Some(item) = self
                        .explorer
                        .items
                        .iter_mut()
                        .find(|item| Some(item.id) == self.explorer.selected)
                {
                    item.favorite = !item.favorite;
                }
            }
            Action::Kind(kind) => self.explorer.filters.kind = kind,
            Action::Provider(provider) => self.explorer.filters.provider = provider,
            Action::Sort(sort) => self.explorer.filters.sort = sort,
            Action::CurrentSection => {
                self.explorer.filters.current_section_only =
                    !self.explorer.filters.current_section_only
            }
            Action::ClearFilters => self.explorer.filters = Filters::default(),
            Action::CreateFolder => {
                let name = self.folder_name.read(cx).value().to_string();
                match self.explorer.create_folder(&name) {
                    Ok(()) => self.dismiss(window, cx),
                    Err(error) => {
                        self.folder_error = Some(error);
                        cx.notify();
                        return;
                    }
                }
            }
            Action::Unavailable(message) => {
                self.notice = message.into();
                self.show_dialog(Dialog::Notice, window, cx);
                cx.notify();
                return;
            }
            Action::Scenario(scenario) => self.explorer.scenario = scenario,
        }
        self.load_cloud(false, false, cx);
        self.refresh(cx);
    }
    fn action_button(
        &self,
        id: impl Into<gpui_kit::ElementId>,
        label: &str,
        icon: &'static str,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Button {
        self.action_button_aligned(id, label, icon, action, false, cx)
    }

    fn action_button_aligned(
        &self,
        id: impl Into<gpui_kit::ElementId>,
        label: &str,
        icon: &'static str,
        action: Action,
        centered: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let auth_busy =
            self.cloud.authenticating || self.cloud.restoring || self.cloud.disconnecting;
        let disabled = match &action {
            Action::Connect | Action::Disconnect | Action::Demo(_) => auth_busy,
            Action::OpenCloudFiles => auth_busy || self.cloud.account.is_none(),
            Action::OpenProvider(id) | Action::CopyLink(id) => {
                self.explorer.demo || self.cloud_item_url(*id).is_none()
            }
            Action::RefreshCloud | Action::MoreCloud => {
                self.cloud.loading || self.cloud.account.is_none() || self.cloud.disconnecting
            }
            _ => false,
        };
        small_button(id)
            .disabled(disabled)
            .with_variant(ButtonVariant::Default)
            .h(px(30.))
            .py_0()
            .px(px(8.))
            .min_w(px(30.))
            .text_size(px(13.))
            .line_height(px(18.2))
            .font_weight(gpui_kit::FontWeight::NORMAL)
            .accessibility_label(label.to_owned())
            .child(
                row()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .when(centered, |content| content.justify_center())
                    .gap(px(6.))
                    .text_size(px(13.))
                    .line_height(px(18.2))
                    .child(match &action {
                        Action::Provider(Some(provider)) => gpui_kit::img(provider.logo())
                            .size(px(18.))
                            .flex_none()
                            .into_any_element(),
                        _ => gpui_kit::component::Icon::default()
                            .path(icon)
                            .size(px(16.))
                            .flex_none()
                            .into_any_element(),
                    })
                    .when(!label.is_empty(), |el| {
                        el.child(gpui_kit::div().min_w_0().truncate().child(label.to_owned()))
                    }),
            )
            .on_click(cx.listener(move |view, _, window, cx| view.act(action.clone(), window, cx)))
    }
    fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = &event.keystroke.key;
        let mods = event.keystroke.modifiers;
        if self.dialog.is_some() {
            if key == "escape" {
                self.dismiss(window, cx);
                cx.notify();
                return true;
            }
            if key == "tab" {
                self.cycle_dialog_focus(mods.shift, window, cx);
                return true;
            }
            if key == "enter" && !mods.alt && !mods.control && !mods.platform {
                let input_focused = match self.dialog {
                    Some(Dialog::Search) => {
                        self.search.read(cx).focus_handle(cx).is_focused(window)
                    }
                    Some(Dialog::Folder) => self
                        .folder_name
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(window),
                    _ => false,
                };
                if input_focused {
                    self.act(
                        if self.dialog == Some(Dialog::Search) {
                            Action::ApplySearch
                        } else {
                            Action::CreateFolder
                        },
                        window,
                        cx,
                    );
                    return true;
                }
            }
            return false;
        }
        if !mods.alt
            && !mods.shift
            && (mods.platform || mods.control)
            && matches!(key.as_str(), "f" | "k")
        {
            self.show_dialog(Dialog::Search, window, cx);
            cx.notify();
            return true;
        }
        if key == "tab" {
            if mods.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            return true;
        }
        if !self.results_focus.is_focused(window) {
            return false;
        }
        if self.global_loading() {
            return matches!(key.as_str(), "enter" | "up" | "down" | "left" | "right");
        }
        if key == "escape" {
            self.explorer.selected = None;
            cx.notify();
            return true;
        }
        if key == "enter"
            && let Some(id) = self.explorer.selected
        {
            self.act(Action::Open(id), window, cx);
            return true;
        }
        let step = match key.as_str() {
            "down" => {
                if self.explorer.cards {
                    self.columns as isize
                } else {
                    1
                }
            }
            "up" => {
                if self.explorer.cards {
                    -(self.columns as isize)
                } else {
                    -1
                }
            }
            "right" if self.explorer.cards => 1,
            "left" if self.explorer.cards => -1,
            _ => return false,
        };
        if !self.results.is_empty() {
            let index = self
                .results
                .iter()
                .position(|item| Some(item.id) == self.explorer.selected);
            let next = index.map_or(0, |index| {
                (index as isize + step).clamp(0, self.results.len() as isize - 1) as usize
            });
            self.explorer.selected = Some(self.results[next].id);
            self.scroll.scroll_to_item(
                if self.explorer.cards {
                    next / self.columns
                } else {
                    next
                },
                ScrollStrategy::Top,
            );
            cx.notify();
        }
        true
    }
}
impl Render for DrivesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        if !self.global_loading()
            && let Some(item) = self.explorer.selected_item().cloned()
        {
            self.ensure_preview(&item, cx);
        }
        let inspector_width = if self.explorer.selected.is_some() {
            (window.viewport_size().width.as_f32() * 0.28).clamp(320., 368.)
        } else {
            0.
        };
        let width = window.viewport_size().width.as_f32() - 212. - inspector_width;
        self.columns = (((width - 20.) / 244.).floor() as usize).clamp(1, 6);
        let main = column()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.titlebar(cx))
            .child(self.cloud_status(cx))
            .when(self.explorer.demo, |el| el.child(self.demo_banner(cx)))
            .child(if self.explorer.section == Section::Providers {
                self.providers(cx).into_any_element()
            } else {
                column()
                    .flex_1()
                    .min_h_0()
                    .child(self.toolbar(cx))
                    .child(
                        row()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .child(self.render_results(window, cx))
                            .when(self.explorer.selected_item().is_some(), |el| {
                                el.child(self.inspector(inspector_width, cx))
                            })
                            .when(self.global_loading(), |el| {
                                el.child(crate::components::loading_overlay(
                                    "drix-loading",
                                    "Carregando arquivos…",
                                ))
                            }),
                    )
                    .child(self.cloud_pagination(cx))
                    .child(self.footer())
                    .into_any_element()
            });
        column()
            .id("drix-window")
            .key_context("DriX")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(px(13.))
            .line_height(px(18.2))
            .font_family("Helvetica Neue")
            .capture_key_down(cx.listener(|view, event, window, cx| {
                if view.handle_key(event, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(row().size_full().child(self.sidebar(cx)).child(main))
            .when(self.dialog.is_some(), |el| el.child(self.render_dialog(cx)))
    }
}
