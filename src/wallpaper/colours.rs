//! Extracts dominant hue and a readable accent color from the current desktop wallpaper.
//! Ported from PixelPerch (MIT, Rover1218).

use std::path::Path;

use super::desk;
use crate::image::{decode_pixels, hsv_to_rgb, rgb_to_hsv};

const LOOK_PX: u32 = 64;
const BOXES: usize = 24;
const GREY: f32 = 0.02;
const ACCENT_LIGHT: f32 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

fn main_hue(bgra: &[u8]) -> Option<(f32, f32)> {
    let mut boxes = [(0f32, 0f32, 0f32, 0f32); BOXES];
    let mut n = 0f32;
    for px in bgra.chunks_exact(4) {
        let (h, s, v) = rgb_to_hsv(
            f32::from(px[2]) / 255.0,
            f32::from(px[1]) / 255.0,
            f32::from(px[0]) / 255.0,
        );
        let w = s * v;
        let b = &mut boxes[(h / 360.0 * BOXES as f32) as usize % BOXES];
        let a = h.to_radians();
        *b = (b.0 + w, b.1 + a.sin() * w, b.2 + a.cos() * w, b.3 + s * w);
        n += 1.0;
    }
    let total: f32 = boxes.iter().map(|b| b.0).sum();
    if n == 0.0 || total / n < GREY {
        return None;
    }
    let around = |i: usize| {
        [BOXES - 1, 0, 1].iter().map(|d| boxes[(i + d) % BOXES]).fold(
            (0.0, 0.0, 0.0, 0.0),
            |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3),
        )
    };
    let best = (0..BOXES)
        .map(around)
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    Some((
        best.1.atan2(best.2).to_degrees().rem_euclid(360.0),
        best.3 / best.0,
    ))
}

fn to_rgb(h: f32, s: f32, v: f32) -> Rgb {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    let to8 = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgb {
        r: to8(r),
        g: to8(g),
        b: to8(b),
    }
}

fn lightness(c: Rgb) -> f32 {
    0.299 * f32::from(c.r) + 0.587 * f32::from(c.g) + 0.114 * f32::from(c.b)
}

pub fn accent_from_bgra(bgra: &[u8]) -> Rgb {
    let Some((hue, s)) = main_hue(bgra) else {
        return Rgb {
            r: 0xE4,
            g: 0xE4,
            b: 0xEA,
        };
    };
    (0..)
        .map(|i| to_rgb(hue, (s.clamp(0.45, 0.75) - 0.05 * i as f32).max(0.0), 1.0))
        .find(|c| lightness(*c) >= ACCENT_LIGHT)
        .unwrap_or(Rgb {
            r: 0xFF,
            g: 0xFF,
            b: 0xFF,
        })
}

pub fn current_desktop_accent() -> Option<Rgb> {
    let path = desk::now()
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.path)
        .find(|p| !p.is_empty())?;
    let bytes = std::fs::read(Path::new(&path)).ok()?;
    let (_, _, px) = decode_pixels(&bytes, LOOK_PX).ok()?;
    Some(accent_from_bgra(&px))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(r: u8, g: u8, b: u8, n: usize) -> Vec<u8> {
        [b, g, r, 255].repeat(n)
    }

    #[test]
    fn extracts_dominant_hue_accent() {
        let px = [fill(200, 110, 30, 30), fill(20, 90, 200, 70)].concat();
        let c = accent_from_bgra(&px);
        assert!(c.b > c.r && lightness(c) >= ACCENT_LIGHT);
    }

    #[test]
    fn grey_image_returns_neutral_accent() {
        let c = accent_from_bgra(&fill(90, 90, 90, 16));
        assert!(c.r.abs_diff(c.b) < 10);
    }
}
