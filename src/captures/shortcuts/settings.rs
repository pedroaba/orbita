use gpui::{
    App, Context, Div, Keystroke, Modifiers, Window,
    component::{
        Selectable,
        button::{Button, ButtonVariants},
    },
    point,
    prelude::*,
    px, size,
};

use super::{Shortcuts, canonical, configure, macos, set_recording};
use crate::{
    components::{TextRole, column, divider, row, text},
    state::{ThemeState, use_theme},
    theme::{BAR_HEIGHT, BODY_SIZE, CARD_RADIUS, RgbExt, spacing},
};

const LABELS: [&str; 2] = ["Tela principal", "Selecionar região ou janela"];
const DEFAULTS: [&str; 2] = ["Command+Shift+3", "Command+Shift+4"];

pub(in crate::captures) fn open_settings(cx: &mut App) -> gpui::Result<()> {
    if let Some(open) = cx.global::<Shortcuts>().window
        && open
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return Ok(());
    }
    let mut options = crate::captures::notice::options("Atalhos de captura", 560., 356., cx);
    options.window_min_size = Some(size(px(520.), px(330.)));
    if let Some(titlebar) = &mut options.titlebar {
        titlebar.appears_transparent = true;
        titlebar.traffic_light_position = Some(point(px(18.), px(18.)));
    }
    let (handle, _) = gpui::open_window(options, cx, |window, cx| {
        ThemeState::observe(window);
        cx.new(|cx| Settings::new(window, cx))
    })?;
    cx.global_mut::<Shortcuts>().window = Some(handle);
    Ok(())
}

struct Settings {
    values: [String; 2],
    recording: Option<usize>,
    modifiers: Modifiers,
    field_errors: [Option<String>; 2],
    message: Option<String>,
    _interceptor: gpui::Subscription,
}

impl Settings {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let id = window.window_handle();
        let view = cx.entity().downgrade();
        let interceptor = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == id
                && view
                    .update(cx, |view, cx| view.record_key(&event.keystroke, cx))
                    .unwrap_or(false)
            {
                cx.stop_propagation();
            }
        });
        cx.observe_window_activation(window, |view, window, cx| {
            if !window.is_window_active() {
                view.stop_recording(cx);
            }
        })
        .detach();

        let state = cx.global::<Shortcuts>();
        Self {
            values: state
                .configured
                .map(|pair| pair.map(canonical))
                .unwrap_or_else(|| DEFAULTS.map(str::to_owned)),
            recording: None,
            modifiers: Modifiers::default(),
            field_errors: [None, None],
            message: state.error.clone(),
            _interceptor: interceptor,
        }
    }

    fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.recording.take().is_some() {
            set_recording(false, cx);
            cx.notify();
        }
    }

    fn record_key(&mut self, key: &Keystroke, cx: &mut Context<Self>) -> bool {
        let Some(index) = self.recording else {
            return false;
        };
        match key.key.as_str() {
            "escape" => self.stop_recording(cx),
            "tab" => {
                self.stop_recording(cx);
                return false;
            }
            _ => match macos::current_hotkey()
                .unwrap_or_else(|| key_string(key).and_then(|value| macos::parse(&value)))
            {
                Ok(hotkey) => {
                    let candidate = canonical(hotkey);
                    self.field_errors[index] =
                        validate_field(&candidate, &self.values[1 - index]).err();
                    if self.field_errors[index].is_none() {
                        self.values[index] = candidate;
                        self.stop_recording(cx);
                    }
                }
                Err(error) => self.field_errors[index] = Some(error),
            },
        }
        cx.notify();
        true
    }

    fn apply(&mut self, turn_off: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        if !turn_off {
            self.field_errors = std::array::from_fn(|index| {
                validate_field(&self.values[index], &self.values[1 - index]).err()
            });
            if self.field_errors.iter().any(Option::is_some) {
                cx.notify();
                return;
            }
        }
        match configure(
            (!turn_off).then(|| self.values.each_ref().map(String::as_str)),
            cx,
        ) {
            Ok(()) => window.remove_window(),
            Err(error) => {
                self.message = Some(error);
                cx.notify();
            }
        }
    }
}

impl Settings {
    fn shortcut_row(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let label = LABELS[index];
        let recording = self.recording == Some(index);
        let value = if recording {
            let preview = modifier_symbols(self.modifiers);
            if preview.is_empty() {
                "Pressione as teclas…".into()
            } else {
                preview
            }
        } else {
            symbols(&self.values[index])
        };
        column()
            .px(spacing::S4)
            .py(spacing::S3)
            .gap_1()
            .when(recording, |row| row.bg(theme.selection.rgb()))
            .child(
                row()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(text(TextRole::Label, label))
                    .child(
                        Button::new(("record-shortcut", index))
                            .label(value)
                            .accessibility_label(label)
                            .outline()
                            .selected(recording)
                            .min_w(px(152.))
                            .tab_index(0)
                            .on_click(cx.listener(move |view, _, window, cx| {
                                view.recording = Some(index);
                                view.modifiers = window.modifiers();
                                view.field_errors[index] = None;
                                set_recording(true, cx);
                                cx.notify();
                            })),
                    ),
            )
            .children(
                self.field_errors[index]
                    .clone()
                    .map(|error| text(TextRole::SmallLabel, error).text_color(theme.error.rgb())),
            )
            .children(recording.then(|| {
                text(
                    TextRole::Metadata,
                    "Esc cancela a gravação. Tab passa ao próximo controle.",
                )
            }))
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        row()
            .items_center()
            .justify_between()
            .gap_2()
            .px(spacing::S5)
            .py(spacing::S3)
            .bg(use_theme().sidebar.rgb())
            .child(
                Button::new("keyboard-settings")
                    .label("Ajustes de Teclado")
                    .outline()
                    .tab_index(0)
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.stop_recording(cx);
                        cx.open_url(
                            "x-apple.systempreferences:com.apple.Keyboard-Settings.extension",
                        );
                    })),
            )
            .child(
                row()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("disable-shortcuts")
                            .label("Desativar")
                            .ghost()
                            .tab_index(0)
                            .on_click(
                                cx.listener(|view, _, window, cx| view.apply(true, window, cx)),
                            ),
                    )
                    .child(
                        Button::new("cancel-shortcuts")
                            .label("Cancelar")
                            .outline()
                            .tab_index(0)
                            .on_click(cx.listener(|view, _, window, cx| {
                                view.stop_recording(cx);
                                window.remove_window();
                            })),
                    )
                    .child(
                        Button::new("apply-shortcuts")
                            .label("Aplicar")
                            .primary()
                            .tab_index(0)
                            .on_click(
                                cx.listener(|view, _, window, cx| view.apply(false, window, cx)),
                            ),
                    ),
            )
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        column()
            .id("rsx-shortcuts")
            .size_full()
            .pt(BAR_HEIGHT)
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(BODY_SIZE)
            .on_modifiers_changed(cx.listener(|view, event: &gpui::ModifiersChangedEvent, _, cx| {
                if view.recording.is_some() {
                    view.modifiers = event.modifiers;
                    cx.notify();
                }
            }))
            .child(
                column()
                    .id("shortcuts-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(spacing::S5)
                    .pb(spacing::S4)
                    .gap(spacing::S4)
                    .child(
                        column()
                            .gap_1()
                            .child(text(TextRole::SectionTitle, "Atalhos de captura"))
                            .child(text(
                                TextRole::Body,
                                "Selecione um atalho e pressione a combinação. Use Command com Shift, Option ou Control e uma letra ou número.",
                            )),
                    )
                    .child(
                        column()
                            .flex_none()
                            .rounded(CARD_RADIUS)
                            .border_1()
                            .border_color(theme.border.rgb())
                            .overflow_hidden()
                            .bg(theme.card.rgb())
                            .child(self.shortcut_row(0, cx))
                            .child(divider())
                            .child(self.shortcut_row(1, cx)),
                    )
                    .children(self.message.clone().map(|message| {
                        text(TextRole::SmallLabel, message).text_color(theme.error.rgb())
                    })),
            )
            .child(divider())
            .child(self.footer(cx))
    }
}

fn validate_field(value: &str, other: &str) -> Result<(), String> {
    let key = macos::parse(value)?;
    if macos::parse(other).ok() == Some(key) {
        return Err("Escolha combinações diferentes para as duas capturas.".into());
    }
    if macos::system_conflict(key)? {
        return Err("Combinação ativa no macOS. Escolha outra ou abra Ajustes de Teclado.".into());
    }
    Ok(())
}

fn key_string(key: &Keystroke) -> Result<String, String> {
    if key.key.len() != 1
        || !key.key.as_bytes()[0].is_ascii_alphanumeric()
        || key.modifiers.function
    {
        return Err("Use uma letra ou número com os modificadores indicados.".into());
    }
    let mods = key.modifiers;
    let mut parts: Vec<_> = [
        (mods.platform, "Command"),
        (mods.control, "Control"),
        (mods.alt, "Option"),
        (mods.shift, "Shift"),
    ]
    .into_iter()
    .filter_map(|(active, name)| active.then_some(name))
    .collect();
    parts.push(&key.key);
    Ok(parts.join("+"))
}

fn symbols(value: &str) -> String {
    value
        .replace("Command", "⌘")
        .replace("Control", "⌃")
        .replace("Option", "⌥")
        .replace("Shift", "⇧")
        .replace('+', " ")
}

fn modifier_symbols(modifiers: Modifiers) -> String {
    [
        (modifiers.platform, "⌘"),
        (modifiers.control, "⌃"),
        (modifiers.alt, "⌥"),
        (modifiers.shift, "⇧"),
    ]
    .into_iter()
    .filter_map(|(active, symbol)| active.then_some(symbol))
    .collect()
}
