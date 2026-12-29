//! Monitor enumeration for choosing wallpaper target resolution.
//! Adapted from PixelPerch (MIT, Rover1218).

use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW};
use windows::core::BOOL;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorRect {
    pub width: u32,
    pub height: u32,
}

/// Returns the dimensions (in physical pixels) of all connected monitors.
pub fn enumerate_sizes() -> Vec<MonitorRect> {
    unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let list = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
        list.push(h);
        BOOL(1)
    }

    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut handles as *mut _ as isize),
        );
    }

    handles
        .into_iter()
        .filter_map(|h| unsafe {
            let mut mi = MONITORINFOEXW::default();
            mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if !GetMonitorInfoW(h, &mut mi as *mut _ as *mut _).as_bool() {
                return None;
            }
            let r = mi.monitorInfo.rcMonitor;
            Some(MonitorRect {
                width: (r.right - r.left).max(1) as u32,
                height: (r.bottom - r.top).max(1) as u32,
            })
        })
        .collect()
}

/// Largest connected monitor size, defaulting to 1920x1080.
pub fn largest_screen_size() -> (u32, u32) {
    enumerate_sizes()
        .into_iter()
        .map(|m| (m.width, m.height))
        .max_by_key(|(w, h)| u64::from(*w) * u64::from(*h))
        .unwrap_or((1920, 1080))
}
