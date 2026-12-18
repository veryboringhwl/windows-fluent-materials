use windows::UI::Color;

/// Native Windows 11 Fluent material variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Material {
    /// Wallpaper-derived Mica (`MicaController` Base).
    Mica,
    /// Stronger-tinted Mica (`MicaController` BaseAlt).
    MicaAlt,
    /// Live host-backdrop Desktop Acrylic.
    Acrylic(AcrylicKind),
}

impl Material {
    /// The default Mica material (`MicaKind::Base`).
    #[must_use]
    pub const fn mica() -> Self {
        Self::Mica
    }

    /// The stronger-tinted Mica Alt material (`MicaKind::BaseAlt`).
    #[must_use]
    pub const fn mica_alt() -> Self {
        Self::MicaAlt
    }

    /// The default Desktop Acrylic material (`DesktopAcrylicKind::Default`).
    #[must_use]
    pub const fn acrylic() -> Self {
        Self::Acrylic(AcrylicKind::Default)
    }

    /// Resolves the official Windows 11 material defaults for `theme`.
    #[must_use]
    pub const fn recipe(self, theme: Theme) -> MaterialRecipe {
        match self {
            Self::Mica => mica_recipe(theme),
            Self::MicaAlt => mica_alt_recipe(theme),
            Self::Acrylic(kind) => acrylic_recipe(kind, theme),
        }
    }

    /// Returns the fallback solid color for `theme`.
    #[must_use]
    pub const fn fallback_color(self, theme: Theme) -> Rgb {
        self.recipe(theme).fallback
    }
}

/// The official `DesktopAcrylicController` material variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AcrylicKind {
    /// Default Desktop Acrylic.
    #[default]
    Default,
    /// Base Desktop Acrylic.
    Base,
    /// Thin Desktop Acrylic.
    Thin,
}

/// The resolved Windows theme used to pick material defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    /// Light theme.
    Light,
    /// Dark theme.
    Dark,
}

impl Theme {
    /// Converts a typical `is_dark` flag into a theme.
    #[must_use]
    pub const fn from_dark(dark: bool) -> Self {
        if dark { Self::Dark } else { Self::Light }
    }

    /// Returns whether this is the dark theme.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

impl From<bool> for Theme {
    fn from(dark: bool) -> Self {
        Self::from_dark(dark)
    }
}

/// A 24-bit sRGB color used by Windows material recipes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb {
    /// Creates an opaque sRGB color.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Converts this color into an opaque `Windows.UI.Color`.
    #[must_use]
    pub const fn to_color(self) -> Color {
        Color { A: 255, R: self.r, G: self.g, B: self.b }
    }

    pub(crate) fn components(self) -> [f32; 3] {
        [f32::from(self.r) / 255.0, f32::from(self.g) / 255.0, f32::from(self.b) / 255.0]
    }
}

impl From<Rgb> for Color {
    fn from(rgb: Rgb) -> Self {
        rgb.to_color()
    }
}

/// Resolved parameters of one Fluent material for a theme.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct MaterialRecipe {
    /// Tint color.
    pub tint: Rgb,
    /// Tint opacity from 0 to 1.
    pub tint_opacity: f32,
    /// Luminosity opacity from 0 to 1.
    pub luminosity_opacity: f32,
    /// Solid color used when the material cannot render.
    pub fallback: Rgb,
    /// Gaussian blur sigma; zero for Mica and 30 for Acrylic.
    pub blur_sigma: f32,
}

const fn mica_recipe(theme: Theme) -> MaterialRecipe {
    let (tint, tint_opacity, fallback) = match theme {
        Theme::Light => (Rgb::new(0xF3, 0xF3, 0xF3), 0.5, Rgb::new(0xF3, 0xF3, 0xF3)),
        Theme::Dark => (Rgb::new(0x20, 0x20, 0x20), 0.8, Rgb::new(0x20, 0x20, 0x20)),
    };
    MaterialRecipe { tint, tint_opacity, luminosity_opacity: 1.0, fallback, blur_sigma: 0.0 }
}

const fn mica_alt_recipe(theme: Theme) -> MaterialRecipe {
    let (tint, tint_opacity, fallback) = match theme {
        Theme::Light => (Rgb::new(0xDA, 0xDA, 0xDA), 0.5, Rgb::new(0xE8, 0xE8, 0xE8)),
        Theme::Dark => (Rgb::new(0x0A, 0x0A, 0x0A), 0.0, Rgb::new(0x20, 0x20, 0x20)),
    };
    MaterialRecipe { tint, tint_opacity, luminosity_opacity: 1.0, fallback, blur_sigma: 0.0 }
}

const fn acrylic_recipe(kind: AcrylicKind, theme: Theme) -> MaterialRecipe {
    let (tint, tint_opacity, luminosity_opacity, fallback) = match (kind, theme) {
        (AcrylicKind::Default, Theme::Light) => {
            (Rgb::new(0xFC, 0xFC, 0xFC), 0.0, 0.85, Rgb::new(0xF9, 0xF9, 0xF9))
        }
        (AcrylicKind::Default, Theme::Dark) => {
            (Rgb::new(0x2C, 0x2C, 0x2C), 0.15, 0.96, Rgb::new(0x2C, 0x2C, 0x2C))
        }
        (AcrylicKind::Base, Theme::Light) => {
            (Rgb::new(0xF3, 0xF3, 0xF3), 0.0, 0.90, Rgb::new(0xEE, 0xEE, 0xEE))
        }
        (AcrylicKind::Base, Theme::Dark) => {
            (Rgb::new(0x20, 0x20, 0x20), 0.5, 0.96, Rgb::new(0x1C, 0x1C, 0x1C))
        }
        (AcrylicKind::Thin, Theme::Light) => {
            (Rgb::new(0xD3, 0xD3, 0xD3), 0.0, 0.44, Rgb::new(0xD3, 0xD3, 0xD3))
        }
        (AcrylicKind::Thin, Theme::Dark) => {
            (Rgb::new(0x54, 0x54, 0x54), 0.0, 0.64, Rgb::new(0x54, 0x54, 0x54))
        }
    };
    MaterialRecipe { tint, tint_opacity, luminosity_opacity, fallback, blur_sigma: 30.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mica_recipes_match_windows_11_defaults() {
        let light = Material::mica().recipe(Theme::Light);
        assert_eq!(light.tint, Rgb::new(0xF3, 0xF3, 0xF3));
        assert_eq!(light.tint_opacity, 0.5);
        assert_eq!(light.luminosity_opacity, 1.0);
        assert_eq!(light.fallback, Rgb::new(0xF3, 0xF3, 0xF3));
        assert_eq!(light.blur_sigma, 0.0);

        let dark = Material::mica().recipe(Theme::Dark);
        assert_eq!(dark.tint, Rgb::new(0x20, 0x20, 0x20));
        assert_eq!(dark.tint_opacity, 0.8);
        assert_eq!(dark.fallback, Rgb::new(0x20, 0x20, 0x20));

        let light = Material::mica_alt().recipe(Theme::Light);
        assert_eq!(light.tint, Rgb::new(0xDA, 0xDA, 0xDA));
        assert_eq!(light.tint_opacity, 0.5);
        assert_eq!(light.fallback, Rgb::new(0xE8, 0xE8, 0xE8));

        let dark = Material::mica_alt().recipe(Theme::Dark);
        assert_eq!(dark.tint, Rgb::new(0x0A, 0x0A, 0x0A));
        assert_eq!(dark.tint_opacity, 0.0);
        assert_eq!(dark.fallback, Rgb::new(0x20, 0x20, 0x20));
    }

    #[test]
    fn acrylic_recipes_match_controller_kinds() {
        let default_light = Material::acrylic().recipe(Theme::Light);
        assert_eq!(default_light.tint, Rgb::new(0xFC, 0xFC, 0xFC));
        assert_eq!(default_light.tint_opacity, 0.0);
        assert_eq!(default_light.luminosity_opacity, 0.85);
        assert_eq!(default_light.fallback, Rgb::new(0xF9, 0xF9, 0xF9));
        assert_eq!(default_light.blur_sigma, 30.0);

        let default_dark = Material::acrylic().recipe(Theme::Dark);
        assert_eq!(default_dark.tint, Rgb::new(0x2C, 0x2C, 0x2C));
        assert_eq!(default_dark.tint_opacity, 0.15);
        assert_eq!(default_dark.luminosity_opacity, 0.96);
        assert_eq!(default_dark.fallback, Rgb::new(0x2C, 0x2C, 0x2C));

        let base_light = Material::Acrylic(AcrylicKind::Base).recipe(Theme::Light);
        assert_eq!(base_light.tint_opacity, 0.0);
        assert_eq!(base_light.luminosity_opacity, 0.90);
        assert_eq!(base_light.fallback, Rgb::new(0xEE, 0xEE, 0xEE));

        let base_dark = Material::Acrylic(AcrylicKind::Base).recipe(Theme::Dark);
        assert_eq!(base_dark.tint, Rgb::new(0x20, 0x20, 0x20));
        assert_eq!(base_dark.tint_opacity, 0.5);
        assert_eq!(base_dark.fallback, Rgb::new(0x1C, 0x1C, 0x1C));

        let thin_light = Material::Acrylic(AcrylicKind::Thin).recipe(Theme::Light);
        assert_eq!(thin_light.tint, Rgb::new(0xD3, 0xD3, 0xD3));
        assert_eq!(thin_light.luminosity_opacity, 0.44);

        let thin_dark = Material::Acrylic(AcrylicKind::Thin).recipe(Theme::Dark);
        assert_eq!(thin_dark.tint, Rgb::new(0x54, 0x54, 0x54));
        assert_eq!(thin_dark.tint_opacity, 0.0);
        assert_eq!(thin_dark.luminosity_opacity, 0.64);
    }

    #[test]
    fn theme_and_color_helpers_work() {
        assert_eq!(Theme::from(false), Theme::Light);
        assert_eq!(Theme::from(true), Theme::Dark);
        assert!(Theme::Dark.is_dark());
        assert_eq!(Material::acrylic().fallback_color(Theme::Dark), Rgb::new(0x2C, 0x2C, 0x2C));
        let color: Color = Rgb::new(0x12, 0x34, 0x56).into();
        assert_eq!((color.A, color.R, color.G, color.B), (255, 0x12, 0x34, 0x56));
    }
}
