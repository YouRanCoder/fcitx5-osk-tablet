use std::{path::PathBuf, result::Result as StdResult};

use getset::{CopyGetters, Getters};
use iced::{
    Color,
    theme::{
        Palette, Theme as IcedTheme,
        palette::{Background, Danger, Extended, Pair, Primary, Secondary, Success, Warning},
    },
};
use serde::{
    Deserialize, Deserializer,
    de::{Error, Unexpected},
};

use crate::store::IdAndConfigPath;

/// Extended visual styling parameters configurable via `[style]` in theme TOML files.
/// Legacy themes without `[style]` automatically derive modern rounded defaults via
/// [`ThemeStyle::from_iced_theme`].
#[derive(Clone, Copy, Debug)]
pub struct ThemeStyle {
    pub keyboard_background: Color,
    pub key_background: Color,
    pub function_key_background: Color,
    pub key_hover: Color,
    pub key_pressed: Color,
    pub key_pressed_text: Color,
    pub text: Color,
    pub secondary_text: Color,
    pub accent: Color,
    pub secondary_accent: Color,
    pub enter_background: Color,
    pub enter_text: Color,
    pub backspace_accent: Color,
    pub modifier_active_background: Color,
    pub modifier_active_text: Color,
    pub toolbar_pill_background: Color,
    pub preedit_background: Color,
    pub preedit_text: Color,
    pub candidate_first_background: Color,
    pub candidate_first_text: Color,
    pub drag_handle_color: Color,
    pub border_color: Color,
    pub key_radius: f32,
    pub window_radius: f32,
    pub row_spacing: Option<f32>,
    pub keyboard_padding: Option<f32>,
    pub keyboard_opacity: f32,
    pub key_opacity: f32,
    pub key_lip_shadow: bool,
    pub enable_shadow: bool,
    pub shadow_opacity: f32,
}

impl ThemeStyle {
    pub fn from_iced_theme(theme: &IcedTheme) -> Self {
        let palette = theme.extended_palette();
        let is_dark = palette.is_dark;

        let (keyboard_background, key_background, function_key_background, key_hover, border_color) =
            if is_dark {
                (
                    palette.background.strong.color,
                    palette.background.neutral.color,
                    palette.background.weak.color,
                    palette.background.stronger.color,
                    palette.background.strongest.color.scale_alpha(0.55),
                )
            } else {
                (
                    palette.background.weak.color,
                    palette.background.base.color,
                    palette.background.strong.color,
                    palette.background.weakest.color,
                    palette.background.strongest.color.scale_alpha(0.45),
                )
            };

        let text = palette.background.base.text;
        let secondary_text = text.scale_alpha(0.68);
        let accent = palette.primary.base.color;
        let secondary_accent = palette.secondary.base.color;
        let accent_text = palette.primary.base.text;

        Self {
            keyboard_background,
            key_background,
            function_key_background,
            key_hover,
            key_pressed: accent,
            key_pressed_text: accent_text,
            text,
            secondary_text,
            accent,
            secondary_accent,
            enter_background: palette.primary.strong.color,
            enter_text: palette.primary.strong.text,
            backspace_accent: palette.danger.base.color,
            modifier_active_background: accent,
            modifier_active_text: accent_text,
            toolbar_pill_background: function_key_background,
            preedit_background: function_key_background,
            preedit_text: if is_dark { secondary_accent } else { accent },
            candidate_first_background: palette.primary.weak.color,
            candidate_first_text: if is_dark {
                accent
            } else {
                palette.primary.weak.text
            },
            drag_handle_color: text.scale_alpha(0.35),
            border_color,
            key_radius: 11.0,
            window_radius: 22.0,
            row_spacing: None,
            keyboard_padding: None,
            keyboard_opacity: 0.94,
            key_opacity: 0.98,
            key_lip_shadow: true,
            enable_shadow: false,
            shadow_opacity: 0.18,
        }
    }

    fn apply_overrides<E>(mut self, raw: RawThemeStyle) -> StdResult<Self, E>
    where
        E: Error,
    {
        macro_rules! override_color {
            ($field:ident) => {
                if let Some(ref value) = raw.$field {
                    self.$field = parse_color(value)?;
                }
            };
        }

        override_color!(keyboard_background);
        override_color!(key_background);
        override_color!(function_key_background);
        override_color!(key_hover);
        override_color!(key_pressed);
        override_color!(key_pressed_text);
        override_color!(text);
        override_color!(secondary_text);
        override_color!(accent);
        override_color!(secondary_accent);
        override_color!(enter_background);
        override_color!(enter_text);
        override_color!(backspace_accent);
        override_color!(modifier_active_background);
        override_color!(modifier_active_text);
        override_color!(toolbar_pill_background);
        override_color!(preedit_background);
        override_color!(preedit_text);
        override_color!(candidate_first_background);
        override_color!(candidate_first_text);
        override_color!(drag_handle_color);
        override_color!(border_color);

        if let Some(r) = raw.key_radius {
            self.key_radius = r.clamp(0.0, 36.0);
        }
        if let Some(r) = raw.window_radius {
            self.window_radius = r.clamp(0.0, 36.0);
        }
        if let Some(s) = raw.row_spacing {
            self.row_spacing = Some(s.clamp(0.0, 24.0));
        }
        if let Some(p) = raw.keyboard_padding {
            self.keyboard_padding = Some(p.clamp(0.0, 32.0));
        }
        if let Some(a) = raw.keyboard_opacity {
            self.keyboard_opacity = a.clamp(0.1, 1.0);
        }
        if let Some(a) = raw.key_opacity {
            self.key_opacity = a.clamp(0.1, 1.0);
        }
        if let Some(lip) = raw.key_lip_shadow {
            self.key_lip_shadow = lip;
        }
        if let Some(enable) = raw.enable_shadow {
            self.enable_shadow = enable;
        }
        if let Some(a) = raw.shadow_opacity {
            self.shadow_opacity = a.clamp(0.0, 1.0);
        }

        Ok(self)
    }
}

#[derive(Deserialize)]
struct RawTheme {
    name: String,
    palette: RawPalette,
    extended_palette: Option<RawExtendedPalette>,
    #[serde(default)]
    style: Option<RawThemeStyle>,
}

#[derive(Deserialize, Default)]
struct RawThemeStyle {
    keyboard_background: Option<String>,
    key_background: Option<String>,
    function_key_background: Option<String>,
    key_hover: Option<String>,
    key_pressed: Option<String>,
    key_pressed_text: Option<String>,
    text: Option<String>,
    secondary_text: Option<String>,
    accent: Option<String>,
    secondary_accent: Option<String>,
    enter_background: Option<String>,
    enter_text: Option<String>,
    backspace_accent: Option<String>,
    modifier_active_background: Option<String>,
    modifier_active_text: Option<String>,
    toolbar_pill_background: Option<String>,
    preedit_background: Option<String>,
    preedit_text: Option<String>,
    candidate_first_background: Option<String>,
    candidate_first_text: Option<String>,
    drag_handle_color: Option<String>,
    border_color: Option<String>,
    key_radius: Option<f32>,
    window_radius: Option<f32>,
    row_spacing: Option<f32>,
    keyboard_padding: Option<f32>,
    keyboard_opacity: Option<f32>,
    key_opacity: Option<f32>,
    key_lip_shadow: Option<bool>,
    enable_shadow: Option<bool>,
    shadow_opacity: Option<f32>,
}

#[derive(Deserialize)]
struct RawPalette {
    background: String,
    text: String,
    primary: String,
    success: String,
    danger: String,
    warning: String,
}

#[derive(Deserialize)]
struct RawExtendedPalette {
    background: RawMoreExtendedPaletteColorSet,
    primary: RawExtendedPaletteColorSet,
    secondary: RawExtendedPaletteColorSet,
    success: RawExtendedPaletteColorSet,
    danger: RawExtendedPaletteColorSet,
    is_dark: bool,
    warning: RawExtendedPaletteColorSet,
}

#[derive(Deserialize)]
struct RawExtendedPaletteColorSet {
    base: RawColorPair,
    weak: RawColorPair,
    strong: RawColorPair,
}

#[derive(Deserialize)]
struct RawMoreExtendedPaletteColorSet {
    base: RawColorPair,
    weak: RawColorPair,
    strong: RawColorPair,
    weakest: RawColorPair,
    weaker: RawColorPair,
    neutral: RawColorPair,
    stronger: RawColorPair,
    strongest: RawColorPair,
}

#[derive(Deserialize)]
struct RawColorPair {
    color: String,
    text: String,
}

#[derive(Getters, CopyGetters)]
pub(crate) struct Theme {
    path: Option<PathBuf>,
    #[getset(get = "pub")]
    name: String,
    #[getset(get = "pub")]
    iced_theme: IcedTheme,
    #[getset(get_copy = "pub")]
    style: ThemeStyle,
}

impl IdAndConfigPath for Theme {
    type IdType = String;

    fn id(&self) -> &Self::IdType {
        &self.name
    }

    fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    fn set_path<T: Into<PathBuf>>(&mut self, path: T) {
        self.path = Some(path.into());
    }
}

impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D>(deserializer: D) -> StdResult<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let RawTheme {
            name,
            palette,
            extended_palette,
            style,
        } = Deserialize::deserialize(deserializer)?;

        let palette = Palette {
            background: parse_color(&palette.background)?,
            text: parse_color(&palette.text)?,
            primary: parse_color(&palette.primary)?,
            success: parse_color(&palette.success)?,
            danger: parse_color(&palette.danger)?,
            warning: parse_color(&palette.warning)?,
        };

        let iced_theme = if let Some(extended) = extended_palette {
            let extended = Extended {
                background: Background {
                    base: parse_color_pair(&extended.background.base)?,
                    weak: parse_color_pair(&extended.background.weak)?,
                    strong: parse_color_pair(&extended.background.strong)?,
                    weakest: parse_color_pair(&extended.background.weakest)?,
                    weaker: parse_color_pair(&extended.background.weaker)?,
                    neutral: parse_color_pair(&extended.background.neutral)?,
                    stronger: parse_color_pair(&extended.background.stronger)?,
                    strongest: parse_color_pair(&extended.background.strongest)?,
                },
                primary: Primary {
                    base: parse_color_pair(&extended.primary.base)?,
                    weak: parse_color_pair(&extended.primary.weak)?,
                    strong: parse_color_pair(&extended.primary.strong)?,
                },
                secondary: Secondary {
                    base: parse_color_pair(&extended.secondary.base)?,
                    weak: parse_color_pair(&extended.secondary.weak)?,
                    strong: parse_color_pair(&extended.secondary.strong)?,
                },
                success: Success {
                    base: parse_color_pair(&extended.success.base)?,
                    weak: parse_color_pair(&extended.success.weak)?,
                    strong: parse_color_pair(&extended.success.strong)?,
                },
                danger: Danger {
                    base: parse_color_pair(&extended.danger.base)?,
                    weak: parse_color_pair(&extended.danger.weak)?,
                    strong: parse_color_pair(&extended.danger.strong)?,
                },
                is_dark: extended.is_dark,
                warning: Warning {
                    base: parse_color_pair(&extended.warning.base)?,
                    weak: parse_color_pair(&extended.warning.weak)?,
                    strong: parse_color_pair(&extended.warning.strong)?,
                },
            };

            IcedTheme::custom_with_fn(name.clone(), palette, |_| extended)
        } else {
            IcedTheme::custom(name.clone(), palette)
        };

        let base_style = ThemeStyle::from_iced_theme(&iced_theme);
        let style = match style {
            Some(raw_style) => base_style.apply_overrides(raw_style)?,
            None => base_style,
        };

        Ok(Theme {
            path: None,
            name,
            iced_theme,
            style,
        })
    }
}

fn parse_color<E>(color: &str) -> StdResult<Color, E>
where
    E: Error,
{
    color.parse().map_err(|_| {
        E::invalid_value(
            Unexpected::Str(color),
            &"`#rrggbb`, `#rrggbbaa`, `#rgb`, or `#rgba`",
        )
    })
}

fn parse_color_pair<E>(pair: &RawColorPair) -> StdResult<Pair, E>
where
    E: Error,
{
    Ok(Pair {
        color: parse_color(&pair.color)?,
        text: parse_color(&pair.text)?,
    })
}
