use super::super::state::{Explorer, Item, Provider, Section};
use super::{
    super::onedrive::{CloudService, Page, RemoteItem, Reply, Request, Service},
    DrivesView,
};
use gpui_kit::Context;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Default)]
pub(super) struct Cloud {
    pub account: Option<String>,
    pub authenticating: bool,
    pub restoring: bool,
    pub disconnecting: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub retry_append: bool,
    sequence: u64,
    pub next: HashMap<Option<u64>, Option<String>>,
    loaded: HashSet<Option<u64>>,
    remote: HashMap<u64, RemoteItem>,
    next_id: u64,
    ids: HashMap<String, u64>,
}
enum Operation {
    Restore,
    Connect,
    Disconnect,
    List {
        folder: Option<u64>,
        append: bool,
        sequence: u64,
    },
}

impl DrivesView {
    pub(super) fn service(&self, cx: &Context<Self>) -> Option<Arc<Service>> {
        cx.try_global::<CloudService>()
            .map(|global| global.service.clone())
    }
    pub(super) fn restore_cloud(&mut self, cx: &mut Context<Self>) {
        self.cloud.restoring = true;
        self.cloud_request(Request::Restore, Operation::Restore, cx);
    }
    pub(super) fn connect_cloud(&mut self, cx: &mut Context<Self>) {
        if self.cloud.authenticating || self.cloud.restoring || self.cloud.disconnecting {
            return;
        }
        self.stop_listing();
        let section = self.explorer.section;
        self.explorer.reset(false);
        if section == Section::Providers {
            self.explorer.navigate(section);
        }
        self.restore_cached_items();
        self.previews.clear();
        self.cloud.authenticating = true;
        self.cloud.error = None;
        let (sender, receiver) = async_channel::bounded::<String>(1);
        cx.spawn(async move |_view, cx| {
            if let Ok(url) = receiver.recv().await {
                cx.update(|cx| cx.open_url(&url));
            }
        })
        .detach();
        self.cloud_request(Request::Connect(sender), Operation::Connect, cx);
    }
    pub(super) fn cancel_cloud(&mut self, cx: &mut Context<Self>) {
        if let Some(service) = self.service(cx) {
            service.cancel_login();
        }
        // Keep the operation pending until listener shutdown / keychain cleanup completes.
        self.cloud.error = None;
        cx.notify();
    }
    pub(super) fn disconnect_cloud(&mut self, cx: &mut Context<Self>) {
        if self.cloud.disconnecting || self.cloud.restoring || self.cloud.authenticating {
            return;
        }
        self.stop_listing();
        self.previews.clear();
        self.cloud.disconnecting = true;
        self.cloud.error = None;
        self.cloud_request(Request::Disconnect, Operation::Disconnect, cx);
    }
    pub(super) fn stop_listing(&mut self) {
        self.cloud.sequence += 1;
        self.cloud.loading = false;
        self.cloud.error = None;
        self.cloud.retry_append = false;
    }
    pub(super) fn load_cloud(&mut self, append: bool, force: bool, cx: &mut Context<Self>) {
        if self.explorer.demo
            || self.cloud.account.is_none()
            || self.cloud.disconnecting
            || !matches!(self.explorer.section, Section::All | Section::OneDrive)
        {
            return;
        }
        let folder = self.explorer.folder;
        if !force && !append && self.cloud.loaded.contains(&folder) {
            return;
        }
        if self.cloud.loading {
            return;
        }
        let next = if append {
            self.cloud.next.get(&folder).cloned().flatten()
        } else {
            None
        };
        if append && next.is_none() {
            return;
        }
        let parent = folder.and_then(|id| self.cloud.remote.get(&id).map(|item| item.id.clone()));
        if folder.is_some() && parent.is_none() {
            return;
        }
        self.cloud.sequence += 1;
        self.cloud.loading = true;
        self.cloud.error = None;
        self.cloud_request(
            Request::List { parent, next },
            Operation::List {
                folder,
                append,
                sequence: self.cloud.sequence,
            },
            cx,
        );
    }
    fn cloud_request(&mut self, request: Request, operation: Operation, cx: &mut Context<Self>) {
        let Some(service) = self.service(cx) else {
            self.cloud.error = Some(
                "Não foi possível iniciar o serviço do OneDrive. Reinicie o aplicativo.".into(),
            );
            self.cloud.restoring = false;
            self.cloud.authenticating = false;
            self.cloud.disconnecting = false;
            self.cloud.loading = false;
            cx.notify();
            return;
        };
        let receiver = service.request(request);
        cx.spawn(async move |view, cx| {
            let Ok(result) = receiver.recv().await else {
                return;
            };
            let _ = view.update(cx, |view, cx| {
                if let Operation::List {
                    folder, sequence, ..
                } = &operation
                {
                    if *sequence != view.cloud.sequence
                        || *folder != view.explorer.folder
                        || view.explorer.demo
                    {
                        return;
                    }
                    view.cloud.loading = false;
                } else {
                    view.cloud.restoring = false;
                    view.cloud.authenticating = false;
                    view.cloud.disconnecting = false;
                }
                match result {
                    Ok(Reply::Account(account)) => {
                        let disconnected = matches!(operation, Operation::Disconnect);
                        view.cloud.account = account;
                        view.cloud.error = None;
                        if disconnected {
                            let sequence = view.cloud.sequence + 1;
                            view.cloud = Cloud {
                                sequence,
                                ..Default::default()
                            };
                            let section = view.explorer.section;
                            view.explorer.reset(false);
                            if section == Section::Providers {
                                view.explorer.navigate(section);
                            }
                        }
                        view.load_cloud(false, false, cx);
                    }
                    Ok(Reply::Page(page)) => {
                        view.cloud.retry_append = false;
                        if let Operation::List { folder, append, .. } = operation {
                            view.cloud
                                .apply_page(&mut view.explorer, folder, append, page);
                        }
                    }
                    Err(error) => {
                        view.cloud.retry_append =
                            matches!(operation, Operation::List { append: true, .. });
                        if error.reconnect {
                            view.previews.clear();
                            view.cloud.account = None;
                            view.cloud.remote.clear();
                            view.cloud.ids.clear();
                            view.cloud.loaded.clear();
                            view.cloud.next.clear();
                            if !view.explorer.demo {
                                let section = view.explorer.section;
                                view.explorer.reset(false);
                                if section == Section::Providers {
                                    view.explorer.navigate(section);
                                }
                            }
                        }
                        view.cloud.error =
                            (error.message != "Login cancelado.").then_some(error.message);
                    }
                }
                // Recompute without moving the list scroll position on pagination.
                view.results = view.explorer.results();
                if view
                    .explorer
                    .selected
                    .is_some_and(|id| !view.results.iter().any(|item| item.id == id))
                {
                    view.explorer.selected = None;
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn expire_cloud(&mut self, message: String, cx: &mut Context<Self>) {
        self.stop_listing();
        self.previews.clear();
        self.cloud.account = None;
        self.cloud.remote.clear();
        self.cloud.ids.clear();
        self.cloud.loaded.clear();
        self.cloud.next.clear();
        self.cloud.error = Some(message);
        if !self.explorer.demo {
            self.explorer.reset(false);
            self.results.clear();
        }
        cx.notify();
    }
    pub(super) fn remote_item_id(&self, id: u64) -> Option<String> {
        self.cloud.remote.get(&id).map(|item| item.id.clone())
    }
    pub(super) fn cloud_item_url(&self, id: u64) -> Option<String> {
        self.cloud
            .remote
            .get(&id)
            .and_then(|item| item.web_url.as_deref())
            .and_then(|url| url::Url::parse(url).ok())
            .filter(|url| {
                url.scheme() == "https"
                    && url.host_str().is_some()
                    && url.username().is_empty()
                    && url.password().is_none()
            })
            .map(|url| url.to_string())
    }
    pub(super) fn open_cloud_file(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(url) = self.cloud_item_url(id) {
            cx.open_url(&url);
        } else {
            self.cloud.error =
                Some("O OneDrive não informou um endereço válido para abrir este arquivo.".into());
            cx.notify();
        }
    }
    pub(super) fn restore_cached_items(&mut self) {
        // Real entries were replaced while demonstrating; reload visited folders on exit.
        self.cloud.loaded.clear();
        self.cloud.next.clear();
    }
}

impl Cloud {
    fn apply_page(
        &mut self,
        explorer: &mut Explorer,
        folder: Option<u64>,
        append: bool,
        page: Page,
    ) {
        if !append {
            // A fresh first page replaces that folder's old listing. Also evict
            // descendants of absent folders so search cannot surface orphaned files.
            let incoming: HashSet<_> = page.value.iter().map(|item| item.id.as_str()).collect();
            let mut removed: HashSet<u64> = explorer
                .items
                .iter()
                .filter(|item| {
                    item.parent == folder
                        && self
                            .remote
                            .get(&item.id)
                            .is_some_and(|remote| !incoming.contains(remote.id.as_str()))
                })
                .map(|item| item.id)
                .collect();
            loop {
                let before = removed.len();
                for item in &explorer.items {
                    if item.parent.is_some_and(|parent| removed.contains(&parent)) {
                        removed.insert(item.id);
                    }
                }
                if removed.len() == before {
                    break;
                }
            }
            explorer.items.retain(|item| !removed.contains(&item.id));
            self.loaded
                .retain(|parent| parent.is_none_or(|parent| !removed.contains(&parent)));
            self.next
                .retain(|parent, _| parent.is_none_or(|parent| !removed.contains(&parent)));
            self.remote.retain(|id, _| !removed.contains(id));
            // Keep string -> UI handle assignments stable if later pages return an item again.
        }
        for remote in page.value {
            let id = *self.ids.entry(remote.id.clone()).or_insert_with(|| {
                self.next_id += 1;
                self.next_id
            });
            explorer.items.retain(|item| item.id != id);
            explorer.items.push(Item {
                id,
                parent: folder,
                name: remote.name.clone(),
                provider: Provider::OneDrive,
                modified: remote.modified.clone(),
                bytes: remote.size,
                directory: remote.folder.is_some(),
                favorite: false,
            });
            self.remote.insert(id, remote);
        }
        self.next.insert(folder, page.next);
        self.loaded.insert(folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(id: &str, name: &str, directory: bool) -> RemoteItem {
        RemoteItem {
            id: id.into(),
            name: name.into(),
            size: 10,
            folder: directory.then(|| serde_json::json!({})),
            modified: "2026-12-11T10:00:00Z".into(),
            web_url: None,
        }
    }
    #[test]
    fn pages_deduplicate_remote_ids_and_keep_ui_handles_stable() {
        let mut cloud = Cloud::default();
        let mut explorer = Explorer::default();
        cloud.apply_page(
            &mut explorer,
            None,
            false,
            Page {
                value: vec![item("a", "before", false)],
                next: Some("cursor".into()),
            },
        );
        let id = explorer.items[0].id;
        cloud.apply_page(
            &mut explorer,
            None,
            true,
            Page {
                value: vec![item("a", "after", false), item("b", "second", false)],
                next: None,
            },
        );
        assert_eq!(explorer.results().len(), 2);
        assert_eq!(
            explorer
                .items
                .iter()
                .find(|item| item.id == id)
                .unwrap()
                .name,
            "after"
        );
        assert_eq!(cloud.next[&None], None);
    }
    #[test]
    fn refreshed_folder_evicts_deleted_subtrees_from_search() {
        let mut cloud = Cloud::default();
        let mut explorer = Explorer::default();
        cloud.apply_page(
            &mut explorer,
            None,
            false,
            Page {
                value: vec![item("folder", "Folder", true)],
                next: None,
            },
        );
        let folder = explorer.items[0].id;
        cloud.apply_page(
            &mut explorer,
            Some(folder),
            false,
            Page {
                value: vec![item("child", "Child", false)],
                next: None,
            },
        );
        cloud.apply_page(
            &mut explorer,
            None,
            false,
            Page {
                value: vec![],
                next: None,
            },
        );
        assert!(explorer.items.is_empty());
        assert!(!cloud.loaded.contains(&Some(folder)));
        assert!(cloud.remote.is_empty());
    }
}
