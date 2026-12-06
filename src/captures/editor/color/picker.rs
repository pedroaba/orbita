use gpui_kit::{
    Context, Entity, EventEmitter, Window,
    component::{
        input::{InputEvent, InputState},
        slider::{SliderEvent, SliderState, SliderValue},
    },
    prelude::*,
};

use crate::captures::{
    color_math::{self, Rgba},
    palette::Palette,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Hsb,
    Rgb,
}

pub(in crate::captures::editor) enum ColorEvent {
    Changed(Rgba),
    Open(bool),
}

pub(in crate::captures::editor) struct Picker {
    pub(super) rgba: Rgba,
    pub(super) hex: Entity<InputState>,
    pub(super) inputs: [Entity<InputState>; 4],
    pub(super) sliders: [Entity<SliderState>; 4],
    pub(super) mode: Mode,
    pub(super) palette: Palette,
    pub(super) errors: [Option<String>; 5],
    pub(super) message: Option<String>,
    hue: f64,
}

impl EventEmitter<ColorEvent> for Picker {}

impl Picker {
    pub(in crate::captures::editor) fn new(
        rgba: Rgba,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let [hue, saturation, brightness] = color_math::hsv(rgba, 0.);
        let values = [hue, saturation * 100., brightness * 100., rgba[3] * 100.];
        let hex = cx.new(|cx| {
            InputState::new(window, cx).default_value(format!("#{}", color_math::hex(rgba, false)))
        });
        let inputs = values.map(|value| {
            cx.new(|cx| InputState::new(window, cx).default_value(format!("{value:.0}")))
        });
        let sliders = std::array::from_fn(|index| {
            cx.new(|_| {
                SliderState::new()
                    .max(1.)
                    .step(0.0025)
                    .default_value((values[index] / if index == 0 { 360. } else { 100. }) as f32)
            })
        });
        cx.subscribe_in(&hex, window, |picker, input, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let value = input.read(cx).value();
                match color_math::parse_hex(value.as_str(), picker.rgba[3]) {
                    Some(color) => {
                        picker.errors[4] = None;
                        if color_math::hex(color, false) != color_math::hex(picker.rgba, false) {
                            picker.apply(color, window, cx);
                        }
                    }
                    None => {
                        picker.errors[4] =
                            Some("HEX inválido. Use seis dígitos, como #F73E63.".into())
                    }
                }
                cx.notify();
            }
        })
        .detach();
        for index in 0..4 {
            cx.subscribe_in(
                &inputs[index],
                window,
                move |picker, input, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        let value = input.read(cx).value();
                        let max = picker.max(index);
                        match value
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .filter(|v| (0.0..=max).contains(v))
                        {
                            Some(value) => {
                                picker.errors[index] = None;
                                if input.read(cx).value().trim()
                                    != format!("{:.0}", picker.values()[index])
                                {
                                    picker.change_channel(index, value, window, cx);
                                }
                            }
                            None => {
                                picker.errors[index] = Some(format!(
                                    "{} aceita valores de 0 a {max:.0}.",
                                    picker.labels()[index]
                                ))
                            }
                        }
                        cx.notify();
                    }
                },
            )
            .detach();
            cx.subscribe_in(
                &sliders[index],
                window,
                move |picker, _, event, window, cx| {
                    if let SliderEvent::Change(SliderValue::Single(value)) = event {
                        picker.errors[index] = None;
                        picker.change_channel(
                            index,
                            f64::from(*value) * picker.max(index),
                            window,
                            cx,
                        );
                    }
                },
            )
            .detach();
        }

        Self {
            rgba,
            hex,
            inputs,
            sliders,
            hue,
            mode: Mode::Hsb,
            palette: Palette::load(),
            errors: Default::default(),
            message: None,
        }
    }

    #[cfg(target_os = "macos")]
    pub(in crate::captures::editor) fn reset(
        &mut self,
        rgba: Rgba,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mode = Mode::Hsb;
        self.errors.fill(None);
        self.hue = 0.;
        self.apply(rgba, window, cx);
    }

    pub(super) fn labels(&self) -> [&'static str; 4] {
        match self.mode {
            Mode::Rgb => ["Vermelho", "Verde", "Azul", "Opacidade"],
            Mode::Hsb => ["Matiz", "Saturação", "Brilho", "Opacidade"],
        }
    }

    fn max(&self, index: usize) -> f64 {
        match (self.mode, index) {
            (_, 3) => 100.,
            (Mode::Rgb, _) => 255.,
            (Mode::Hsb, 0) => 360.,
            (Mode::Hsb, _) => 100.,
        }
    }

    fn values(&self) -> [f64; 4] {
        let [r, g, b, a] = self.rgba;
        match self.mode {
            Mode::Rgb => [r * 255., g * 255., b * 255., a * 100.],
            Mode::Hsb => {
                let [h, s, b] = color_math::hsv(self.rgba, self.hue);
                [h, s * 100., b * 100., a * 100.]
            }
        }
    }

    pub(super) fn change_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        if self.mode != mode {
            self.mode = mode;
            self.errors[..4].fill(None);
            self.sync(window, cx);
        }
    }

    fn change_channel(
        &mut self,
        index: usize,
        value: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut color = self.rgba;
        match (self.mode, index) {
            (_, 3) => color[3] = value / 100.,
            (Mode::Rgb, _) => color[index] = value / 255.,
            (Mode::Hsb, _) => {
                let mut hsv = color_math::hsv(color, self.hue);
                hsv[index] = if index == 0 { value } else { value / 100. };
                self.hue = hsv[0];
                color = color_math::rgb(hsv, color[3]);
            }
        }
        self.apply(color, window, cx);
    }

    pub(in crate::captures::editor::color) fn apply(
        &mut self,
        rgba: Rgba,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rgba = rgba.map(|value| value.clamp(0., 1.));
        self.hue = color_math::hsv(self.rgba, self.hue)[0];
        self.message = None;
        self.sync(window, cx);
        cx.emit(ColorEvent::Changed(self.rgba));
    }

    fn sync(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.errors[4].is_none() {
            self.hex.update(cx, |field, cx| {
                field.set_value(
                    format!("#{}", color_math::hex(self.rgba, false)),
                    window,
                    cx,
                )
            });
        }
        for (i, value) in self.values().into_iter().enumerate() {
            self.sliders[i].update(cx, |slider, cx| {
                slider.set_value((value / self.max(i)) as f32, window, cx)
            });
            if self.errors[i].is_none() {
                self.inputs[i].update(cx, |field, cx| {
                    field.set_value(format!("{value:.0}"), window, cx)
                });
            }
        }
        cx.notify();
    }
}
