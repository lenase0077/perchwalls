//! WIC image decoding, center-cropping to screen aspect ratio, JPEG saving, and color conversion.
//! Adapted from PixelPerch (MIT, Rover1218).

use std::path::Path;

use windows::Win32::Foundation::GENERIC_WRITE;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatJpeg, GUID_WICPixelFormat24bppBGR,
    GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapEncoderNoCache, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand, WICRect,
};
use windows::Win32::System::Com::StructuredStorage::PROPBAG2;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{HSTRING, PWSTR, Result, w};

const JPEG_QUALITY: f32 = 0.93;

pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r + m, g + m, b + m)
}

/// Decodes encoded image bytes into premultiplied BGRA scaled to fit within `max_px`.
pub fn decode_pixels(bytes: &[u8], max_px: u32) -> Result<(u32, u32, Vec<u8>)> {
    unsafe {
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder =
            wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h)?;
        let scale = (max_px as f32 / w.max(h).max(1) as f32).min(1.0);
        let tw = ((w as f32 * scale) as u32).max(1);
        let th = ((h as f32 * scale) as u32).max(1);
        let scaler = wic.CreateBitmapScaler()?;
        scaler.Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)?;
        let conv = wic.CreateFormatConverter()?;
        conv.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )?;
        let stride = tw * 4;
        let mut px = vec![0u8; (stride * th) as usize];
        conv.CopyPixels(std::ptr::null(), stride, &mut px)?;
        Ok((tw, th, px))
    }
}

/// Center crop rect matching aspect ratio of `to`: (x, y, width, height).
pub fn middle((w, h): (u32, u32), to: (u32, u32)) -> (u32, u32, u32, u32) {
    let (tw, th) = (u64::from(to.0.max(1)), u64::from(to.1.max(1)));
    let fit_w = (u64::from(h) * tw / th).clamp(1, u64::from(w.max(1))) as u32;
    let fit_h = (u64::from(w) * th / tw).clamp(1, u64::from(h.max(1))) as u32;
    ((w - fit_w.min(w)) / 2, (h - fit_h.min(h)) / 2, fit_w, fit_h)
}

/// Crops an encoded picture to the target resolution and writes it as a high-quality JPEG.
pub fn save_cut(bytes: &[u8], to: (u32, u32), file: &Path) -> Result<()> {
    unsafe {
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder =
            wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h)?;
        let (x, y, cw, ch) = middle((w, h), to);
        let cut = wic.CreateBitmapClipper()?;
        cut.Initialize(
            &frame,
            &WICRect {
                X: x as i32,
                Y: y as i32,
                Width: cw as i32,
                Height: ch as i32,
            },
        )?;
        let conv = wic.CreateFormatConverter()?;
        conv.Initialize(
            &cut,
            &GUID_WICPixelFormat24bppBGR,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )?;
        let scaler = wic.CreateBitmapScaler()?;
        scaler.Initialize(&conv, to.0, to.1, WICBitmapInterpolationModeFant)?;

        let out = wic.CreateStream()?;
        out.InitializeFromFilename(&HSTRING::from(file), GENERIC_WRITE.0)?;
        let encoder = wic.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        encoder.Initialize(&out, WICBitmapEncoderNoCache)?;
        let (mut page, mut options) = (None, None);
        encoder.CreateNewFrame(&mut page, &mut options)?;
        let page = page.ok_or_else(windows::core::Error::from_thread)?;
        if let Some(o) = &options {
            let mut name: Vec<u16> = w!("ImageQuality").as_wide().iter().copied().chain([0]).collect();
            let quality = PROPBAG2 {
                pstrName: PWSTR(name.as_mut_ptr()),
                ..Default::default()
            };
            o.Write(1, &quality, &VARIANT::from(JPEG_QUALITY))?;
        }
        page.Initialize(options.as_ref())?;
        page.SetSize(to.0, to.1)?;
        page.SetPixelFormat(&mut GUID_WICPixelFormat24bppBGR.clone())?;
        page.WriteSource(&scaler, std::ptr::null())?;
        page.Commit()?;
        encoder.Commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_crop_matches_target_ratio() {
        assert_eq!(middle((3840, 2160), (1920, 1080)), (0, 0, 3840, 2160));
        assert_eq!(middle((3440, 1440), (1920, 1080)), (440, 0, 2560, 1440));
        assert_eq!(middle((1920, 1200), (1920, 1080)), (0, 60, 1920, 1080));
    }
}
