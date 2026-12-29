//! Windows desktop wallpaper queries and setters via IDesktopWallpaper COM
//! with SystemParametersInfoW fallback. Ported from PixelPerch (MIT, Rover1218).

use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyW, RegGetValueW,
    RegOpenKeyExW,
};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub screen: String,
    pub path: String,
}

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

fn taken(s: PWSTR) -> String {
    if s.is_null() {
        return String::new();
    }
    unsafe {
        let out = s.to_string().unwrap_or_default();
        CoTaskMemFree(Some(s.0 as *const _));
        out
    }
}

pub fn now() -> Result<Vec<Slot>> {
    match now_desktop() {
        Ok(slots) if !slots.is_empty() => Ok(slots),
        _ => now_spi(),
    }
}

fn now_desktop() -> Result<Vec<Slot>> {
    let d = desktop()?;
    unsafe {
        let mut out = Vec::new();
        for i in 0..d.GetMonitorDevicePathCount()? {
            let screen = taken(d.GetMonitorDevicePathAt(i)?);
            let there = d
                .GetMonitorRECT(&HSTRING::from(&screen))
                .is_ok_and(|r| r.right > r.left);
            if there {
                let path = taken(d.GetWallpaper(&HSTRING::from(&screen))?);
                out.push(Slot { screen, path });
            }
        }
        Ok(out)
    }
}

fn now_spi() -> Result<Vec<Slot>> {
    let mut buf = [0u16; 1024];
    unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )?;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Ok(vec![Slot {
        screen: String::new(),
        path: String::from_utf16_lossy(&buf[..len]),
    }])
}

/// Pictures configured on Windows virtual desktops, so cleanup never deletes an active one.
pub fn on_virtual_desktops() -> Vec<String> {
    const DESKTOPS: PCWSTR =
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops\\Desktops");
    let mut out = Vec::new();
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, DESKTOPS, None, KEY_READ, &mut key).is_err() {
            return out;
        }
        let mut name = [0u16; 256];
        for i in 0.. {
            if RegEnumKeyW(key, i, Some(&mut name)).is_err() {
                break;
            }
            let mut path = [0u16; 1024];
            let mut len = size_of_val(&path) as u32;
            let read = RegGetValueW(
                key,
                PCWSTR(name.as_ptr()),
                w!("Wallpaper"),
                RRF_RT_REG_SZ,
                None,
                Some(path.as_mut_ptr().cast()),
                Some(&mut len),
            );
            if read.is_ok() {
                out.push(String::from_utf16_lossy(
                    &path[..(len as usize / 2).saturating_sub(1)],
                ));
            }
        }
        let _ = RegCloseKey(key);
    }
    out.retain(|p| !p.is_empty());
    out
}

fn set_spi(path: &str) -> Result<()> {
    let wide = HSTRING::from(path);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
}

pub fn set_all(path: &str) -> Result<()> {
    let res = desktop().and_then(|d| unsafe { d.SetWallpaper(PCWSTR::null(), &HSTRING::from(path)) });
    res.or_else(|_| set_spi(path))
}

pub fn set_each(slots: &[Slot]) -> Result<()> {
    let Some(first) = slots.first() else {
        return Ok(());
    };
    if slots.iter().all(|s| s.path.is_empty()) {
        return set_spi("");
    }
    if slots.iter().all(|s| s.path == first.path) {
        return set_all(&first.path);
    }
    let Ok(d) = desktop() else {
        return slots
            .iter()
            .find(|s| !s.path.is_empty())
            .map_or(Ok(()), |s| set_spi(&s.path));
    };
    let mut done = Ok(());
    for s in slots.iter().filter(|s| !s.path.is_empty()) {
        let r = unsafe { d.SetWallpaper(&HSTRING::from(&s.screen), &HSTRING::from(&s.path)) };
        done = done.and(r);
    }
    done
}
