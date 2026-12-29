//! RustyFiles `look.json` integration: parsing, fallback discovery, and change watching.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rf_glass::LookParams;
use serde::Deserialize;
use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::Win32::Globalization::GetUserDefaultLocaleName;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Parses `#RRGGBB` or `#RRGGBBAA`.
    pub fn parse_hex(s: &str) -> Option<Self> {
        let hex = s.trim().strip_prefix('#')?;
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Self::rgba8(r, g, b, 255))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Self::rgba8(r, g, b, a))
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Mica,
    MicaAlt,
    Acrylic,
    Solid,
    Glass,
}

impl Material {
    fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "mica" => Material::Mica,
            "mica_alt" => Material::MicaAlt,
            "acrylic" => Material::Acrylic,
            "glass" => Material::Glass,
            _ => Material::Solid,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassSettings {
    pub frost: f32,
    pub tint: f32,
    pub refraction: f32,
    pub saturation: f32,
    pub surface: f32,
}

impl GlassSettings {
    pub fn to_params(self) -> LookParams {
        LookParams {
            frost: self.frost,
            tint: self.tint,
            refraction: self.refraction,
            saturation: self.saturation,
        }
        .clamped()
    }
}

impl Default for GlassSettings {
    fn default() -> Self {
        Self {
            frost: 52.0,
            tint: 50.0,
            refraction: 67.0,
            saturation: 62.0,
            surface: 50.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Palette {
    pub window: Color,
    pub content: Color,
    pub card: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    pub border: Color,
    pub divider: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub hover: Color,
    pub pressed: Color,
    pub selection: Color,
    pub danger: Color,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            window: Color::rgba8(0x20, 0x20, 0x20, 0xD8),
            content: Color::rgba8(0x16, 0x16, 0x18, 0x90),
            card: Color::rgba8(0x2C, 0x2C, 0x2E, 0xE8),
            text: Color::rgba8(0xFF, 0xFF, 0xFF, 0xF0),
            text_secondary: Color::rgba8(0xFF, 0xFF, 0xFF, 0xB3),
            text_tertiary: Color::rgba8(0xFF, 0xFF, 0xFF, 0x75),
            border: Color::rgba8(0xFF, 0xFF, 0xFF, 0x18),
            divider: Color::rgba8(0xFF, 0xFF, 0xFF, 0x12),
            accent: Color::rgba8(0x4C, 0xC2, 0xFF, 0xFF),
            accent_text: Color::rgba8(0x00, 0x00, 0x00, 0xE8),
            hover: Color::rgba8(0xFF, 0xFF, 0xFF, 0x12),
            pressed: Color::rgba8(0xFF, 0xFF, 0xFF, 0x1E),
            selection: Color::rgba8(0xFF, 0xFF, 0xFF, 0x16),
            danger: Color::rgba8(0xFF, 0x99, 0xA4, 0xFF),
        }
    }

    pub fn black() -> Self {
        Self {
            window: Color::rgba8(0x00, 0x00, 0x00, 0xFF),
            content: Color::rgba8(0x08, 0x08, 0x0A, 0xFF),
            card: Color::rgba8(0x14, 0x14, 0x16, 0xFF),
            ..Self::dark()
        }
    }

    pub fn light() -> Self {
        Self {
            window: Color::rgba8(0xF3, 0xF3, 0xF3, 0xE0),
            content: Color::rgba8(0xFF, 0xFF, 0xFF, 0xA8),
            card: Color::rgba8(0xFF, 0xFF, 0xFF, 0xF0),
            text: Color::rgba8(0x14, 0x14, 0x14, 0xF0),
            text_secondary: Color::rgba8(0x14, 0x14, 0x14, 0xB3),
            text_tertiary: Color::rgba8(0x14, 0x14, 0x14, 0x75),
            border: Color::rgba8(0x00, 0x00, 0x00, 0x14),
            divider: Color::rgba8(0x00, 0x00, 0x00, 0x10),
            accent: Color::rgba8(0x00, 0x67, 0xC0, 0xFF),
            accent_text: Color::rgba8(0xFF, 0xFF, 0xFF, 0xF5),
            hover: Color::rgba8(0x00, 0x00, 0x00, 0x0B),
            pressed: Color::rgba8(0x00, 0x00, 0x00, 0x14),
            selection: Color::rgba8(0x00, 0x00, 0x00, 0x0F),
            danger: Color::rgba8(0xC4, 0x2B, 0x1C, 0xFF),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Look {
    pub theme: String,
    pub language: String,
    pub font: String,
    pub text_percent: f32,
    pub material: Material,
    pub glass: Option<GlassSettings>,
    pub palette: Palette,
}

impl Look {
    pub fn is_dark(&self) -> bool {
        self.theme != "light"
    }

    pub fn is_black(&self) -> bool {
        self.theme == "black"
    }

    pub fn text_scale(&self) -> f32 {
        (self.text_percent / 100.0).clamp(0.8, 1.4)
    }

    pub fn system_fallback(cli_theme: Option<&str>, cli_lang: Option<&str>) -> Self {
        let dark = match cli_theme.unwrap_or("system") {
            "light" => false,
            "dark" | "black" => true,
            _ => system_is_dark(),
        };
        let theme = match cli_theme {
            Some("light") => "light",
            Some("black") => "black",
            Some("dark") => "dark",
            _ if dark => "dark",
            _ => "light",
        }
        .to_string();
        let palette = match theme.as_str() {
            "light" => Palette::light(),
            "black" => Palette::black(),
            _ => Palette::dark(),
        };
        let language = cli_lang
            .filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("system"))
            .map(str::to_string)
            .unwrap_or_else(system_language);
        Self {
            theme,
            language,
            font: "Segoe UI Variable Text".into(),
            text_percent: 100.0,
            material: if dark { Material::Mica } else { Material::Mica },
            glass: None,
            palette,
        }
    }
}

fn system_is_dark() -> bool {
    UISettings::new()
        .and_then(|s| s.GetColorValue(UIColorType::Background))
        .map(|c| (u16::from(c.R) + u16::from(c.G) + u16::from(c.B)) < 384)
        .unwrap_or(true)
}

fn system_language() -> String {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut buf) };
    if n > 1 {
        String::from_utf16_lossy(&buf[..(n as usize - 1)])
    } else {
        "en".into()
    }
}

/// Finds `look.json`:
/// 1. `RUSTYFILES_LOOK` environment variable
/// 2. Two directories above the executable (`<addons>\look.json`)
pub fn find_look_path() -> Option<PathBuf> {
    if let Some(env) = std::env::var_os("RUSTYFILES_LOOK") {
        let p = PathBuf::from(env);
        if p.exists() {
            return Some(p);
        }
        return Some(p);
    }
    let exe = std::env::current_exe().ok()?;
    let candidate = exe.parent()?.parent()?.parent()?.join("look.json");
    candidate.exists().then_some(candidate)
}

#[derive(Deserialize)]
struct RawLook {
    theme: Option<String>,
    language: Option<String>,
    accent: Option<String>,
    font: Option<String>,
    text_percent: Option<f32>,
    material: Option<String>,
    glass: Option<RawGlass>,
    colors: Option<RawColors>,
}

#[derive(Deserialize)]
struct RawGlass {
    frost: Option<f32>,
    tint: Option<f32>,
    refraction: Option<f32>,
    saturation: Option<f32>,
    surface: Option<f32>,
}

#[derive(Deserialize)]
struct RawColors {
    window: Option<String>,
    content: Option<String>,
    card: Option<String>,
    text: Option<String>,
    text_secondary: Option<String>,
    text_tertiary: Option<String>,
    border: Option<String>,
    divider: Option<String>,
    accent: Option<String>,
    accent_text: Option<String>,
    hover: Option<String>,
    pressed: Option<String>,
    selection: Option<String>,
    danger: Option<String>,
}

pub fn parse_look_json(bytes: &[u8], fallback_theme: Option<&str>, fallback_lang: Option<&str>) -> Option<Look> {
    let raw: RawLook = serde_json::from_slice(bytes).ok()?;
    let mut look = Look::system_fallback(raw.theme.as_deref().or(fallback_theme), raw.language.as_deref().or(fallback_lang));

    if let Some(f) = raw.font.filter(|s| !s.trim().is_empty()) {
        look.font = f;
    }
    if let Some(tp) = raw.text_percent.filter(|v| v.is_finite()) {
        look.text_percent = tp.clamp(75.0, 150.0);
    }
    if let Some(m) = raw.material {
        look.material = Material::parse(&m);
    }
    if look.is_black() {
        look.material = Material::Solid;
    }
    if let Some(g) = raw.glass {
        let def = GlassSettings::default();
        look.glass = Some(GlassSettings {
            frost: g.frost.unwrap_or(def.frost),
            tint: g.tint.unwrap_or(def.tint),
            refraction: g.refraction.unwrap_or(def.refraction),
            saturation: g.saturation.unwrap_or(def.saturation),
            surface: g.surface.unwrap_or(def.surface),
        });
    }
    if let Some(acc) = raw.accent.as_deref().and_then(Color::parse_hex) {
        look.palette.accent = acc;
    }
    if let Some(c) = raw.colors {
        let apply = |dst: &mut Color, src: Option<String>| {
            if let Some(parsed) = src.as_deref().and_then(Color::parse_hex) {
                *dst = parsed;
            }
        };
        apply(&mut look.palette.window, c.window);
        apply(&mut look.palette.content, c.content);
        apply(&mut look.palette.card, c.card);
        apply(&mut look.palette.text, c.text);
        apply(&mut look.palette.text_secondary, c.text_secondary);
        apply(&mut look.palette.text_tertiary, c.text_tertiary);
        apply(&mut look.palette.border, c.border);
        apply(&mut look.palette.divider, c.divider);
        apply(&mut look.palette.accent, c.accent);
        apply(&mut look.palette.accent_text, c.accent_text);
        apply(&mut look.palette.hover, c.hover);
        apply(&mut look.palette.pressed, c.pressed);
        apply(&mut look.palette.selection, c.selection);
        apply(&mut look.palette.danger, c.danger);
    }
    Some(look)
}

pub fn load_look(path: Option<&Path>, cli_theme: Option<&str>, cli_lang: Option<&str>) -> Look {
    if let Some(p) = path
        && let Ok(bytes) = std::fs::read(p)
        && let Some(look) = parse_look_json(&bytes, cli_theme, cli_lang)
    {
        return look;
    }
    Look::system_fallback(cli_theme, cli_lang)
}

/// Watches `look.json` for atomic updates via modified timestamp polling (low overhead, no extra crate).
pub fn spawn_watcher(path: PathBuf, on_change: impl Fn() + Send + 'static) {
    let _ = std::thread::Builder::new().name("look-watch".into()).spawn(move || {
        let mut last: Option<SystemTime> = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        loop {
            std::thread::sleep(Duration::from_millis(600));
            let now = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            if now.is_some() && now != last {
                last = now;
                on_change();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_rgb_and_rgba() {
        let a = Color::parse_hex("#29F7FF").unwrap();
        assert!((a.r - 0x29 as f32 / 255.0).abs() < 0.01);
        assert!((a.a - 1.0).abs() < 0.001);
        let b = Color::parse_hex("#20202066").unwrap();
        assert!((b.a - 0x66 as f32 / 255.0).abs() < 0.01);
        assert!(Color::parse_hex("bad").is_none());
    }

    #[test]
    fn parses_rustyfiles_look_sample() {
        let sample = r##"{
            "version": 1,
            "theme": "dark",
            "language": "es",
            "accent": "#29F7FF",
            "font": "Segoe UI Variable Text",
            "text_percent": 112,
            "material": "glass",
            "glass": { "frost": 40, "tint": 55, "refraction": 70, "saturation": 60, "surface": 45 },
            "colors": { "window": "#20202066", "card": "#2C2C2C" }
        }"##;
        let look = parse_look_json(sample.as_bytes(), None, None).unwrap();
        assert_eq!(look.theme, "dark");
        assert_eq!(look.language, "es");
        assert_eq!(look.material, Material::Glass);
        assert_eq!(look.text_percent, 112.0);
        assert!(look.glass.is_some());
    }
}
