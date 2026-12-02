use super::{
    color_math::{self, Rgba},
    preferences,
};

const FILE_NAME: &str = "rsx-colors";
const DEFAULT: &str = "F73E63FF,F76B2FFF,F7CD7FFF,49A7DBFF,12CD32FF";

pub(super) struct Palette(Vec<Rgba>);

impl Palette {
    pub(super) fn load() -> Self {
        let saved = preferences::read(FILE_NAME).unwrap_or_else(|_| DEFAULT.into());
        // Read the line-based format used by earlier versions of the port.
        let colors = color_math::decode_palette(&saved.lines().collect::<Vec<_>>().join(","));
        Self(colors)
    }

    pub(super) fn colors(&self) -> &[Rgba] {
        &self.0
    }

    pub(super) fn save_color(&mut self, color: Rgba) -> Result<(), String> {
        let canonical = color_math::hex(color, true);
        if self
            .0
            .iter()
            .any(|color| color_math::hex(*color, true) == canonical)
        {
            return Ok(());
        }
        let mut colors = self.0.clone();
        colors.push(color);
        preferences::write(FILE_NAME, &color_math::encode_palette(&colors))
            .map_err(|error| format!("Não foi possível salvar a cor: {error}"))?;
        self.0 = colors;
        Ok(())
    }
}
