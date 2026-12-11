use super::{
    super::state::{Item, Scenario},
    DrivesView,
};
use crate::{
    components::{column, row},
    state::use_theme,
    theme::RgbExt,
};
use gpui_kit::component::Icon;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Context, ObjectFit, ParentElement, RenderImage,
    StyledImage, Task, img, prelude::*, px,
};
use std::{collections::HashMap, sync::Arc, time::Duration};

#[derive(Default)]
pub(super) struct Previews {
    entries: HashMap<u64, Entry>,
    epoch: u64,
    clock: u64,
}
struct Entry {
    version: String,
    stamp: u64,
    state: State,
    _task: Task<()>,
}
enum State {
    Loading,
    Ready(Arc<RenderImage>),
    Unavailable,
    Failed,
}
impl Previews {
    pub fn clear(&mut self) {
        self.epoch += 1;
        self.entries.clear();
    }
    pub fn remove(&mut self, id: u64) {
        self.entries.remove(&id);
    }
}
pub(super) fn media_kind(item: &Item) -> Option<&'static str> {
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
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "heic" | "heif" | "avif" | "bmp" | "tif"
        | "tiff" => Some("image.svg"),
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "wmv" | "mpg" | "mpeg" => {
            Some("video.svg")
        }
        _ => None,
    }
}
impl DrivesView {
    pub(super) fn ensure_preview(&mut self, item: &Item, cx: &mut Context<Self>) {
        if self.explorer.demo || self.cloud.account.is_none() || media_kind(item).is_none() {
            return;
        }
        self.previews.clock += 1;
        if let Some(entry) = self.previews.entries.get_mut(&item.id)
            && entry.version == item.modified
        {
            entry.stamp = self.previews.clock;
            return;
        }
        let Some(remote) = self.remote_item_id(item.id) else {
            return;
        };
        let Some(service) = self.service(cx) else {
            return;
        };
        // Keep decoded textures and pending work bounded. Dropping the task also
        // closes its receiver, allowing queued service work to be skipped.
        if self.previews.entries.len() >= 48 {
            let oldest = self
                .previews
                .entries
                .iter()
                .filter(|(id, _)| Some(**id) != self.explorer.selected)
                .min_by_key(|(_, entry)| entry.stamp)
                .map(|(id, _)| *id);
            if let Some(oldest) = oldest {
                self.previews.entries.remove(&oldest);
            }
        }
        let receiver = service.preview(remote);
        let id = item.id;
        let epoch = self.previews.epoch;
        let version = item.modified.clone();
        let expected = version.clone();
        let task = cx.spawn(async move |view, cx| {
            let Ok(result) = receiver.recv().await else {
                return;
            };
            let _ = view.update(cx, |view, cx| {
                if view.previews.epoch != epoch {
                    return;
                }
                if let Err(error) = &result
                    && error.reconnect
                {
                    view.expire_cloud(error.message.clone(), cx);
                    return;
                }
                if let Some(entry) = view
                    .previews
                    .entries
                    .get_mut(&id)
                    .filter(|entry| entry.version == expected)
                {
                    entry.state = match result {
                        Ok(Some(image)) => State::Ready(image),
                        Ok(None) => State::Unavailable,
                        Err(_) => State::Failed,
                    };
                    cx.notify();
                }
            });
        });
        self.previews.entries.insert(
            id,
            Entry {
                version,
                stamp: self.previews.clock,
                state: State::Loading,
                _task: task,
            },
        );
    }
    pub(super) fn preview_failed(&self, id: u64) -> bool {
        self.previews
            .entries
            .get(&id)
            .is_some_and(|entry| matches!(entry.state, State::Failed | State::Unavailable))
    }
    pub(super) fn media_preview(&self, item: &Item, fit: ObjectFit) -> Option<AnyElement> {
        let glyph = media_kind(item)?;
        let state = self
            .previews
            .entries
            .get(&item.id)
            .map(|entry| &entry.state);
        if let Some(State::Ready(image)) = state {
            let theme = use_theme();
            return Some(
                column()
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .bg(theme.preview.rgb())
                    .child(
                        img(image.clone())
                            .size_full()
                            .object_fit(fit)
                            .with_animation(
                                ("preview-reveal", item.id),
                                Animation::new(Duration::from_millis(
                                    crate::theme::motion_tokens::PREVIEW_REVEAL_MS,
                                )),
                                |el, value| el.opacity(value),
                            ),
                    )
                    .when(glyph == "video.svg", |el| {
                        el.child(
                            row()
                                .absolute()
                                .bottom(px(8.))
                                .right(px(8.))
                                .p(px(5.))
                                .rounded(px(6.))
                                .bg(gpui_kit::rgba(0x00000099))
                                .child(
                                    Icon::default()
                                        .path("play.svg")
                                        .size(px(16.))
                                        .text_color(gpui_kit::rgb(0xffffff)),
                                ),
                        )
                    })
                    .into_any_element(),
            );
        }
        if self.global_loading() {
            return None;
        }
        let demo_loading = self.explorer.demo && self.explorer.scenario == Scenario::Loading;
        if matches!(state, Some(State::Loading))
            || (!self.explorer.demo && state.is_none())
            || demo_loading
        {
            return Some(loading(item.id, glyph));
        }
        None
    }
}
fn loading(id: u64, glyph: &'static str) -> AnyElement {
    let theme = use_theme();
    column()
        .id(("preview-loading", id))
        .aria_label("Carregando prévia…")
        .relative()
        .size_full()
        .items_center()
        .justify_center()
        .bg(theme.preview.rgb())
        .child(
            column()
                .absolute()
                .bottom(px(8.))
                .left(px(12.))
                .gap(px(4.))
                .child(
                    column()
                        .w(px(74.))
                        .h(px(5.))
                        .rounded(px(3.))
                        .bg(theme.hover.rgb()),
                )
                .child(
                    column()
                        .w(px(42.))
                        .h(px(4.))
                        .rounded(px(3.))
                        .bg(theme.hover.rgb()),
                ),
        )
        .child(crate::components::loading_indicator(
            ("preview-progress", id),
            glyph,
            58.,
            crate::theme::motion_tokens::PREVIEW_LOADING_MS,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_image_and_video_files_request_previews() {
        let items = super::super::super::catalog::demo_items();
        assert!(
            media_kind(
                items
                    .iter()
                    .find(|item| item.name.ends_with(".png"))
                    .unwrap()
            )
            .is_some()
        );
        assert!(
            media_kind(
                items
                    .iter()
                    .find(|item| item.name.ends_with(".mp4"))
                    .unwrap()
            )
            .is_some()
        );
        assert!(media_kind(items.iter().find(|item| item.directory).unwrap()).is_none());
        assert!(
            media_kind(
                items
                    .iter()
                    .find(|item| item.name.ends_with(".pdf"))
                    .unwrap()
            )
            .is_none()
        );
    }
}
