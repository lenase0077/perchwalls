//! PerchWalls UI: custom borderless header bar, section chips, responsive 16:9 wallpaper grid,
//! Yours backup card, Daily toggle, and live status footer — all following rustyfiles' look.json.

use std::collections::HashMap;

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_BRUSH_PROPERTIES1, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NONE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT, ID2D1Bitmap1,
};
use windows_numerics::{Matrix3x2, Vector2};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_WORD_WRAPPING_NO_WRAP, IDWriteTextFormat,
};
use windows::core::HSTRING;

use crate::i18n::{Lang, Status};
use crate::look::{Color, Look, Material};
use crate::render::Renderer;
use crate::wallpaper::colours::Rgb;
use crate::wallpaper::sources::{Picture, SECTIONS, Section, SourceKind};
use crate::wallpaper::Pick;

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }

    fn d2d(self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.w,
            bottom: self.y + self.h,
        }
    }

    fn rounded(self, r: f32) -> D2D1_ROUNDED_RECT {
        D2D1_ROUNDED_RECT {
            rect: self.d2d(),
            radiusX: r,
            radiusY: r,
        }
    }

    fn inset(self, d: f32) -> Self {
        Self {
            x: self.x + d,
            y: self.y + d,
            w: (self.w - 2.0 * d).max(0.0),
            h: (self.h - 2.0 * d).max(0.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    None,
    DragBar,
    MinBtn,
    MaxBtn,
    CloseBtn,
    Section(Section),
    DailyToggle,
    RefreshBtn,
    FolderBtn,
    Card(Pick),
    RetryBtn,
}

pub struct HitRect {
    pub rect: Rect,
    pub hit: Hit,
}

pub struct AppState {
    pub look: Look,
    pub lang: Lang,
    pub section: Section,
    pub daily: Option<Section>,
    pub pictures: HashMap<Section, Vec<Picture>>,
    pub thumbs: HashMap<Pick, ID2D1Bitmap1>,
    pub current: Pick,
    pub applying: Option<Pick>,
    pub loading: bool,
    /// Untranslated error key, resolved against the current language during drawing.
    pub error: Option<String>,
    pub status: Option<Status>,
    pub palette_accent: Option<Rgb>,
    pub screen_size: (u32, u32),
    pub scroll: f32,
    pub max_scroll: f32,
    pub hover: Hit,
    pub pressed: Hit,
    pub hits: Vec<HitRect>,
    pub grid_clip: Rect,
    pub header_h: f32,
    pub is_maximized: bool,
    pub glass_active: bool,
}

impl AppState {
    pub fn cards(&self) -> Vec<(Pick, String, Option<SourceKind>)> {
        let mut out = Vec::new();
        let list = self.pictures.get(&self.section);
        if let Some(pics) = list {
            if let Some(first) = pics.first() {
                out.push((
                    Pick::Picture(first.id.clone()),
                    first.title.clone(),
                    Some(first.source_kind()),
                ));
            }
            out.push((Pick::Yours, self.lang.yours().to_string(), None));
            for p in pics.iter().skip(1) {
                out.push((
                    Pick::Picture(p.id.clone()),
                    p.title.clone(),
                    Some(p.source_kind()),
                ));
            }
        } else {
            out.push((Pick::Yours, self.lang.yours().to_string(), None));
        }
        out
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Hit {
        for h in self.hits.iter().rev() {
            if h.rect.contains(x, y) {
                // Keep card hits clipped to the scrollable grid area.
                if matches!(h.hit, Hit::Card(_)) && !self.grid_clip.contains(x, y) {
                    continue;
                }
                return h.hit.clone();
            }
        }
        Hit::None
    }

    pub fn scroll_by(&mut self, delta: f32) {
        self.scroll = (self.scroll + delta).clamp(0.0, self.max_scroll.max(0.0));
    }
}

struct Fonts {
    title: IDWriteTextFormat,
    body: IDWriteTextFormat,
    small: IDWriteTextFormat,
    chip: IDWriteTextFormat,
    caption: IDWriteTextFormat,
}

fn make_font(
    r: &Renderer,
    family: &str,
    size: f32,
    weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    halign: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
) -> Option<IDWriteTextFormat> {
    let f = unsafe {
        r.dwrite
            .CreateTextFormat(
                &HSTRING::from(family),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                &HSTRING::from("en-US"),
            )
            .ok()
    }?;
    unsafe {
        let _ = f.SetTextAlignment(halign);
        let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
    }
    Some(f)
}

fn build_fonts(r: &Renderer, look: &Look) -> Option<Fonts> {
    let s = look.text_scale();
    let fam = &look.font;
    Some(Fonts {
        title: make_font(r, fam, 15.0 * s, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        body: make_font(r, fam, 12.5 * s, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        small: make_font(r, fam, 11.5 * s, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        chip: make_font(r, fam, 12.0 * s, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        caption: make_font(r, fam, 11.0 * s, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING)?,
    })
}

fn draw_text(r: &Renderer, text: &str, rect: Rect, font: &IDWriteTextFormat, color: Color, clip: bool) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    r.set_color(color);
    let opts = if clip {
        D2D1_DRAW_TEXT_OPTIONS_CLIP
    } else {
        D2D1_DRAW_TEXT_OPTIONS_NONE
    };
    unsafe {
        r.d2d_ctx
            .DrawText(&wide, font, &rect.d2d(), &r.brush, opts, Default::default());
    }
}

fn estimate_text_width(text: &str, scale: f32) -> f32 {
    let units: f32 = text
        .chars()
        .map(|c| if c.is_ascii() { 7.4 } else { 11.8 })
        .sum();
    units * scale
}

fn fill_round(r: &Renderer, rect: Rect, radius: f32, color: Color) {
    r.set_color(color);
    unsafe {
        r.d2d_ctx.FillRoundedRectangle(&rect.rounded(radius), &r.brush);
    }
}

fn stroke_round(r: &Renderer, rect: Rect, radius: f32, color: Color, width: f32) {
    r.set_color(color);
    unsafe {
        r.d2d_ctx
            .DrawRoundedRectangle(&rect.rounded(radius), &r.brush, width, None);
    }
}

fn fill_rect(r: &Renderer, rect: Rect, color: Color) {
    r.set_color(color);
    unsafe {
        r.d2d_ctx.FillRectangle(&rect.d2d(), &r.brush);
    }
}

fn draw_rounded_bitmap(r: &Renderer, bmp: &ID2D1Bitmap1, rect: Rect, radius: f32) {
    let size = unsafe { bmp.GetSize() };
    if size.width <= 0.0 || size.height <= 0.0 || rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    // Cover fit so thumbnails always fill the 16:9 card cleanly with zero distortion.
    let scale = (rect.w / size.width).max(rect.h / size.height);
    let draw_w = size.width * scale;
    let draw_h = size.height * scale;
    let tx = rect.x + (rect.w - draw_w) * 0.5;
    let ty = rect.y + (rect.h - draw_h) * 0.5;

    let props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
        extendModeX: D2D1_EXTEND_MODE_CLAMP,
        extendModeY: D2D1_EXTEND_MODE_CLAMP,
        interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
    };
    if let Ok(brush) = unsafe { r.d2d_ctx.CreateBitmapBrush(bmp, Some(&props), None) } {
        let transform = Matrix3x2 {
            M11: scale,
            M12: 0.0,
            M21: 0.0,
            M22: scale,
            M31: tx,
            M32: ty,
        };
        unsafe {
            brush.SetTransform(&transform);
            r.d2d_ctx.FillRoundedRectangle(&rect.rounded(radius), &brush);
        }
    }
}

fn neutral_surface(look: &Look) -> Color {
    if look.is_dark() {
        Color::rgba8(0xFF, 0xFF, 0xFF, 0x0F)
    } else {
        Color::rgba8(0x00, 0x00, 0x00, 0x0A)
    }
}

fn neutral_surface_hover(look: &Look) -> Color {
    if look.is_dark() {
        Color::rgba8(0xFF, 0xFF, 0xFF, 0x1A)
    } else {
        Color::rgba8(0x00, 0x00, 0x00, 0x12)
    }
}

fn draw_line(r: &Renderer, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
    r.set_color(color);
    unsafe {
        r.d2d_ctx.DrawLine(
            Vector2 { X: x1, Y: y1 },
            Vector2 { X: x2, Y: y2 },
            &r.brush,
            width,
            None,
        );
    }
}

fn window_wash(look: &Look, glass_active: bool) -> Color {
    if look.is_black() {
        return Color::rgba8(0, 0, 0, 0xFF);
    }
    if glass_active {
        let strength = look
            .glass
            .map(|g| (g.surface / 100.0).clamp(0.0, 1.0))
            .unwrap_or(0.5);
        // Blend lightly so HyperGlass shines through while preserving text contrast.
        let alpha = (0.18 + 0.56 * strength).clamp(0.18, 0.78);
        return look.palette.window.with_alpha(alpha);
    }
    match look.material {
        Material::Mica | Material::MicaAlt => look.palette.window.with_alpha(if look.is_dark() { 0.62 } else { 0.68 }),
        Material::Acrylic => look.palette.window.with_alpha(if look.is_dark() { 0.56 } else { 0.62 }),
        Material::Solid | Material::Glass => look.palette.window.with_alpha(1.0),
    }
}

pub fn draw(r: &Renderer, state: &mut AppState) {
    let (w, h) = r.size_dip();
    let look = state.look.clone();
    let p = &look.palette;
    let Some(fonts) = build_fonts(r, &look) else {
        return;
    };

    state.hits.clear();
    let pad = 20.0;
    let header_h = 50.0;
    let chips_h = 34.0;
    let footer_h = 36.0;
    state.header_h = header_h;

    r.begin();

    // Base wash over HyperGlass / Mica / Acrylic / Solid.
    fill_rect(r, Rect { x: 0.0, y: 0.0, w, h }, window_wash(&look, state.glass_active));

    // Top bar drag area.
    state.hits.push(HitRect {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w,
            h: header_h,
        },
        hit: Hit::DragBar,
    });

    // Window caption buttons (right side, centered vertically in the header bar).
    let btn_w = 44.0;
    let btn_h = header_h;
    let close_rect = Rect {
        x: w - btn_w,
        y: 0.0,
        w: btn_w,
        h: btn_h,
    };
    let max_rect = Rect {
        x: w - btn_w * 2.0,
        y: 0.0,
        w: btn_w,
        h: btn_h,
    };
    let min_rect = Rect {
        x: w - btn_w * 3.0,
        y: 0.0,
        w: btn_w,
        h: btn_h,
    };
    let cy = btn_h * 0.5;

    // Minimize
    if state.hover == Hit::MinBtn {
        fill_rect(r, min_rect, p.hover);
    }
    draw_line(
        r,
        min_rect.x + 17.0,
        cy,
        min_rect.x + 27.0,
        cy,
        p.text_secondary,
        1.2,
    );
    state.hits.push(HitRect {
        rect: min_rect,
        hit: Hit::MinBtn,
    });

    // Maximize / Restore
    if state.hover == Hit::MaxBtn {
        fill_rect(r, max_rect, p.hover);
    }
    let sq = Rect {
        x: max_rect.x + 17.0,
        y: cy - 5.0,
        w: 10.0,
        h: 10.0,
    };
    stroke_round(r, sq, 1.5, p.text_secondary, 1.15);
    state.hits.push(HitRect {
        rect: max_rect,
        hit: Hit::MaxBtn,
    });

    // Close
    if state.hover == Hit::CloseBtn {
        fill_rect(r, close_rect, Color::rgba8(0xC4, 0x2B, 0x1C, 0xFF));
    }
    let xcol = if state.hover == Hit::CloseBtn {
        Color::rgba8(0xFF, 0xFF, 0xFF, 0xFF)
    } else {
        p.text_secondary
    };
    draw_line(r, close_rect.x + 17.0, cy - 5.0, close_rect.x + 27.0, cy + 5.0, xcol, 1.25);
    draw_line(r, close_rect.x + 27.0, cy - 5.0, close_rect.x + 17.0, cy + 5.0, xcol, 1.25);
    state.hits.push(HitRect {
        rect: close_rect,
        hit: Hit::CloseBtn,
    });

    // Title & extracted desktop wallpaper accent dot.
    let dot_color = state
        .palette_accent
        .map(|c| Color::rgba8(c.r, c.g, c.b, 0xFF))
        .unwrap_or(p.accent);
    fill_round(
        r,
        Rect {
            x: pad,
            y: 18.0,
            w: 14.0,
            h: 14.0,
        },
        7.0,
        dot_color,
    );
    stroke_round(
        r,
        Rect {
            x: pad,
            y: 18.0,
            w: 14.0,
            h: 14.0,
        },
        7.0,
        p.border,
        1.0,
    );
    draw_text(
        r,
        "PerchWalls",
        Rect {
            x: pad + 22.0,
            y: 8.0,
            w: 180.0,
            h: 34.0,
        },
        &fonts.title,
        p.text,
        true,
    );

    // Header action controls (Folder, Refresh, Daily switch) left of caption buttons.
    let action_y = 11.0;
    let action_h = 28.0;
    let mut rx = min_rect.x - 12.0;

    // Daily toggle pill
    let daily_on = state.daily == Some(state.section);
    let daily_label_w = estimate_text_width(state.lang.daily(), look.text_scale()).max(36.0);
    let daily_w = (daily_label_w + 52.0).max(96.0);
    rx -= daily_w;
    let daily_rect = Rect {
        x: rx,
        y: action_y,
        w: daily_w,
        h: action_h,
    };
    let daily_bg = if daily_on {
        p.accent.with_alpha(0.22)
    } else if state.hover == Hit::DailyToggle {
        neutral_surface_hover(&look)
    } else {
        neutral_surface(&look)
    };
    fill_round(r, daily_rect, 8.0, daily_bg);
    stroke_round(
        r,
        daily_rect,
        8.0,
        if daily_on { p.accent.with_alpha(0.75) } else { p.border },
        1.0,
    );
    draw_text(
        r,
        state.lang.daily(),
        Rect {
            x: daily_rect.x + 10.0,
            y: daily_rect.y,
            w: daily_w - 46.0,
            h: daily_rect.h,
        },
        &fonts.small,
        if daily_on { p.accent } else { p.text_secondary },
        true,
    );
    let sw = Rect {
        x: daily_rect.x + daily_rect.w - 32.0,
        y: daily_rect.y + 7.0,
        w: 24.0,
        h: 14.0,
    };
    fill_round(r, sw, 7.0, if daily_on { p.accent } else { p.text_tertiary.with_alpha(0.45) });
    let knob_x = if daily_on { sw.x + 12.0 } else { sw.x + 2.0 };
    fill_round(
        r,
        Rect {
            x: knob_x,
            y: sw.y + 2.0,
            w: 10.0,
            h: 10.0,
        },
        5.0,
        if daily_on { p.accent_text } else { Color::rgba8(0xFF, 0xFF, 0xFF, 0xF0) },
    );
    state.hits.push(HitRect {
        rect: daily_rect,
        hit: Hit::DailyToggle,
    });

    // Refresh button
    rx -= 8.0;
    let ref_w = (estimate_text_width(state.lang.refresh(), look.text_scale()) + 26.0).max(84.0);
    rx -= ref_w;
    let ref_rect = Rect {
        x: rx,
        y: action_y,
        w: ref_w,
        h: action_h,
    };
    fill_round(
        r,
        ref_rect,
        8.0,
        if state.hover == Hit::RefreshBtn {
            neutral_surface_hover(&look)
        } else {
            neutral_surface(&look)
        },
    );
    stroke_round(r, ref_rect, 8.0, p.border, 1.0);
    draw_text(r, state.lang.refresh(), ref_rect, &fonts.chip, p.text, true);
    state.hits.push(HitRect {
        rect: ref_rect,
        hit: Hit::RefreshBtn,
    });

    // Folder button
    rx -= 8.0;
    let fol_w = (estimate_text_width(state.lang.open_folder(), look.text_scale()) + 24.0).max(74.0);
    rx -= fol_w;
    let fol_rect = Rect {
        x: rx,
        y: action_y,
        w: fol_w,
        h: action_h,
    };
    fill_round(
        r,
        fol_rect,
        8.0,
        if state.hover == Hit::FolderBtn {
            neutral_surface_hover(&look)
        } else {
            neutral_surface(&look)
        },
    );
    stroke_round(r, fol_rect, 8.0, p.border, 1.0);
    draw_text(r, state.lang.open_folder(), fol_rect, &fonts.chip, p.text, true);
    state.hits.push(HitRect {
        rect: fol_rect,
        hit: Hit::FolderBtn,
    });

    // Subtle divider under header
    draw_line(r, 0.0, header_h, w, header_h, p.divider, 1.0);

    // Section chips row
    let chips_y = header_h + 12.0;
    let mut cx = pad;
    let chip_gap = 6.0;
    for sec in SECTIONS {
        let label = state.lang.section(sec);
        let cw = (estimate_text_width(label, look.text_scale()) + 24.0).max(58.0);
        if cx + cw > w - pad {
            break;
        }
        let rect = Rect {
            x: cx,
            y: chips_y,
            w: cw,
            h: chips_h - 4.0,
        };
        let active = state.section == sec;
        let hovered = state.hover == Hit::Section(sec);
        let bg = if active {
            p.accent
        } else if hovered {
            neutral_surface_hover(&look)
        } else {
            neutral_surface(&look)
        };
        fill_round(r, rect, 8.0, bg);
        if !active {
            stroke_round(r, rect, 8.0, p.border, 1.0);
        }
        draw_text(
            r,
            label,
            rect,
            &fonts.chip,
            if active { p.accent_text } else { p.text_secondary },
            true,
        );
        state.hits.push(HitRect {
            rect,
            hit: Hit::Section(sec),
        });
        cx += cw + chip_gap;
    }

    // Content panel behind the grid
    let grid_top = chips_y + chips_h + 10.0;
    let grid_bottom = h - footer_h - 10.0;
    let grid_area = Rect {
        x: pad,
        y: grid_top,
        w: (w - pad * 2.0).max(1.0),
        h: (grid_bottom - grid_top).max(1.0),
    };
    state.grid_clip = grid_area;

    let content_bg = if state.glass_active {
        p.content.with_alpha(p.content.a.min(0.45))
    } else {
        p.content
    };
    fill_round(r, grid_area, 12.0, content_bg);
    stroke_round(r, grid_area, 12.0, p.border, 1.0);

    // Responsive 16:9 card grid
    let cards = state.cards();
    let inner_pad = 14.0;
    let gap = 12.0;
    let usable_w = (grid_area.w - inner_pad * 2.0).max(100.0);
    let cols = ((usable_w + gap) / 236.0).floor().clamp(1.0, 5.0) as usize;
    let card_w = (usable_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32;
    let card_h = (card_w * 9.0 / 16.0).round();

    let rows = cards.len().div_ceil(cols);
    let total_h = inner_pad * 2.0 + rows as f32 * card_h + rows.saturating_sub(1) as f32 * gap;
    state.max_scroll = (total_h - grid_area.h).max(0.0);
    state.scroll = state.scroll.clamp(0.0, state.max_scroll);

    unsafe {
        r.d2d_ctx.PushAxisAlignedClip(&grid_area.inset(1.0).d2d(), windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
    }

    if cards.len() <= 1 && state.loading {
        draw_text(r, state.lang.loading(), grid_area, &fonts.chip, p.text_secondary, true);
    }

    for (idx, (pick, title, source)) in cards.iter().enumerate() {
        let col = idx % cols;
        let row = idx / cols;
        let rect = Rect {
            x: grid_area.x + inner_pad + col as f32 * (card_w + gap),
            y: grid_area.y + inner_pad + row as f32 * (card_h + gap) - state.scroll,
            w: card_w,
            h: card_h,
        };
        if rect.y + rect.h < grid_area.y || rect.y > grid_area.y + grid_area.h {
            continue;
        }

        let is_current = &state.current == pick;
        let is_applying = state.applying.as_ref() == Some(pick);
        let is_hover = state.hover == Hit::Card(pick.clone());

        // Card placeholder background
        fill_round(r, rect, 10.0, p.card);

        // Thumbnail bitmap clipped cleanly to rounded corners via bitmap brush.
        if let Some(bmp) = state.thumbs.get(pick) {
            draw_rounded_bitmap(r, bmp, rect.inset(1.0), 9.0);
        } else {
            let placeholder_label = if *pick == Pick::Yours {
                state.lang.yours()
            } else {
                "…"
            };
            draw_text(r, placeholder_label, rect, &fonts.chip, p.text_tertiary, true);
        }

        // Bottom caption shade on hover, Yours card, or when applying.
        let show_label = is_hover || *pick == Pick::Yours || is_applying;
        if show_label {
            let shade = Rect {
                x: rect.x + 6.0,
                y: rect.y + rect.h - 32.0,
                w: rect.w - 12.0,
                h: 26.0,
            };
            fill_round(r, shade, 6.0, Color::rgba8(0x10, 0x10, 0x12, 0xB8));
            let label = if is_applying {
                state.lang.applying()
            } else if !title.is_empty() {
                title.as_str()
            } else if let Some(src) = source {
                match src {
                    SourceKind::Bing => state.lang.source_bing(),
                    SourceKind::Wallhaven => state.lang.source_wallhaven(),
                    SourceKind::Picsum => state.lang.source_picsum(),
                }
            } else {
                state.lang.click_to_apply()
            };
            draw_text(
                r,
                label,
                Rect {
                    x: shade.x + 8.0,
                    y: shade.y,
                    w: shade.w - 16.0,
                    h: shade.h,
                },
                &fonts.small,
                Color::rgba8(0xFF, 0xFF, 0xFF, 0xF0),
                true,
            );
        }

        // Active / hover border ring
        if is_current || is_applying {
            stroke_round(r, rect.inset(1.0), 10.0, p.accent, 2.5);
            // Active pill badge in top-right corner
            let btext = if is_applying { "…" } else { state.lang.current() };
            let badge_w = (estimate_text_width(btext, look.text_scale()) + 18.0).max(46.0);
            let badge = Rect {
                x: rect.x + rect.w - badge_w - 8.0,
                y: rect.y + 8.0,
                w: badge_w,
                h: 20.0,
            };
            fill_round(r, badge, 10.0, p.accent);
            draw_text(r, btext, badge, &fonts.chip, p.accent_text, true);
        } else if is_hover {
            stroke_round(r, rect.inset(1.0), 10.0, p.accent.with_alpha(0.75), 1.8);
        } else {
            stroke_round(r, rect, 10.0, p.border, 1.0);
        }

        state.hits.push(HitRect {
            rect,
            hit: Hit::Card(pick.clone()),
        });
    }

    // Empty/offline message + retry button
    if let Some(err) = &state.error {
        let banner_h = 38.0;
        let banner = Rect {
            x: grid_area.x + 14.0,
            y: grid_area.y + grid_area.h - banner_h - 12.0,
            w: (grid_area.w - 28.0).max(100.0),
            h: banner_h,
        };
        fill_round(r, banner, 9.0, Color::rgba8(0x16, 0x16, 0x18, 0xEE));
        stroke_round(r, banner, 9.0, p.danger.with_alpha(0.7), 1.0);
        draw_text(
            r,
            &state.lang.translate_error(err),
            Rect {
                x: banner.x + 12.0,
                y: banner.y,
                w: banner.w - 110.0,
                h: banner.h,
            },
            &fonts.body,
            p.danger,
            true,
        );
        let retry_w = (estimate_text_width(state.lang.retry(), look.text_scale()) + 24.0).max(82.0);
        let retry_rect = Rect {
            x: banner.x + banner.w - retry_w - 10.0,
            y: banner.y + 6.0,
            w: retry_w,
            h: 26.0,
        };
        fill_round(
            r,
            retry_rect,
            6.0,
            if state.hover == Hit::RetryBtn { p.hover } else { p.selection },
        );
        stroke_round(r, retry_rect, 6.0, p.border, 1.0);
        draw_text(r, state.lang.retry(), retry_rect, &fonts.chip, p.text, true);
        state.hits.push(HitRect {
            rect: retry_rect,
            hit: Hit::RetryBtn,
        });
    } else if cards.len() <= 1 && !state.loading {
        draw_text(r, state.lang.no_pictures(), grid_area, &fonts.body, p.text_tertiary, true);
    }

    // Thin scrollbar thumb if scrollable
    if state.max_scroll > 1.0 {
        let track_h = grid_area.h - 24.0;
        let thumb_h = (track_h * (grid_area.h / total_h)).max(30.0);
        let thumb_y = grid_area.y + 12.0 + (state.scroll / state.max_scroll) * (track_h - thumb_h);
        fill_round(
            r,
            Rect {
                x: grid_area.x + grid_area.w - 6.0,
                y: thumb_y,
                w: 3.5,
                h: thumb_h,
            },
            2.0,
            p.text_tertiary.with_alpha(0.55),
        );
    }

    unsafe {
        r.d2d_ctx.PopAxisAlignedClip();
    }

    // Footer status bar
    let footer_y = h - footer_h;
    draw_line(r, 0.0, footer_y, w, footer_y, p.divider, 1.0);

    let left_status = if let Some(s) = &state.status {
        s.label(state.lang).to_string()
    } else if let Hit::Card(pick) = &state.hover {
        match cards.iter().find(|(k, _, _)| k == pick) {
            Some((_, title, Some(src))) => {
                let sname = match src {
                    SourceKind::Bing => state.lang.source_bing(),
                    SourceKind::Wallhaven => state.lang.source_wallhaven(),
                    SourceKind::Picsum => state.lang.source_picsum(),
                };
                if title.is_empty() {
                    sname.to_string()
                } else {
                    format!("{title} · {sname}")
                }
            }
            Some((Pick::Yours, _, _)) => state.lang.yours().to_string(),
            _ => String::new(),
        }
    } else if state.loading {
        state.lang.loading().to_string()
    } else {
        state.lang.daily_tip().to_string()
    };

    draw_text(
        r,
        &left_status,
        Rect {
            x: pad,
            y: footer_y,
            w: (w - 220.0).max(80.0),
            h: footer_h,
        },
        &fonts.small,
        p.text_secondary,
        true,
    );

    let right_info = format!(
        "{}×{}  ·  {}",
        state.screen_size.0,
        state.screen_size.1,
        if state.glass_active {
            "HyperGlass"
        } else {
            match look.material {
                Material::Mica => "Mica",
                Material::MicaAlt => "Mica Alt",
                Material::Acrylic => state.lang.material_acrylic(),
                Material::Solid | Material::Glass => state.lang.material_solid(),
            }
        }
    );
    draw_text(
        r,
        &right_info,
        Rect {
            x: w - pad - 190.0,
            y: footer_y,
            w: 190.0,
            h: footer_h,
        },
        &fonts.caption,
        p.text_tertiary,
        true,
    );

    // Subtle outer border when not maximized
    if !state.is_maximized {
        stroke_round(
            r,
            Rect {
                x: 0.5,
                y: 0.5,
                w: w - 1.0,
                h: h - 1.0,
            },
            8.0,
            p.border,
            1.0,
        );
    }

    let _ = r.end();
}
