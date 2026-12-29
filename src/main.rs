//! PerchWalls — Daily wallpaper picker add-on for rustyfiles.
//! Wallpaper sourcing, caching, backup ("Yours"), and accent extraction ported from
//! PixelPerch (MIT, Rover1218). HyperGlass backdrop powered by rf-glass (rustyfiles, MIT).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod config;
mod dates;
mod i18n;
mod image;
mod log;
mod look;
mod monitors;
mod net;
mod render;
mod schedule;
mod ui;
mod wallpaper;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use crossbeam_channel::{Receiver, Sender, unbounded};
use rf_glass::GlassState;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{ScreenToClient, ValidateRect};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE, VK_F5,
    VK_R,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClientRect, GetMessageW, GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION,
    HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW, IsZoomed, LoadCursorW,
    MSG, PostMessageW, PostQuitMessage, RegisterClassW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE,
    SC_RESTORE, SW_SHOW, SendMessageW, SetWindowPos, ShowWindow, SPI_SETDESKWALLPAPER,
    SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, TranslateMessage, WM_APP, WM_DESTROY,
    WM_DPICHANGED, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_SETTINGCHANGE, WM_SIZE, WM_SYSCOMMAND,
    WM_TIMER, WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
    WS_POPUP, WS_THICKFRAME,
};
use windows::core::{BOOL, HSTRING, PCWSTR, w};

const WM_MOUSELEAVE: u32 = 0x02A3;

use cli::Args;
use i18n::Lang;
use look::{Look, Material};
use render::Renderer;
use ui::{AppState, Hit};
use wallpaper::News;
use wallpaper::Pick;

const WM_APP_NEWS: u32 = WM_APP + 1;
const WM_APP_LOOK: u32 = WM_APP + 2;
const TIMER_GLASS_CHECK: usize = 1;
const TIMER_STATUS_CLEAR: usize = 2;

static LOOK_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static CLI_ARGS: OnceLock<Args> = OnceLock::new();

struct Context {
    hwnd: HWND,
    renderer: Renderer,
    state: AppState,
    tx: Sender<News>,
    rx: Receiver<News>,
    cfg: config::AppConfig,
    tracking_mouse: bool,
    glass_pending: bool,
}

thread_local! {
    static APP: RefCell<Option<Context>> = const { RefCell::new(None) };
}

fn post_wakeup(hwnd: HWND, msg: u32) {
    let h = hwnd.0 as isize;
    if h != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(h as *mut _)), msg, WPARAM(0), LPARAM(0));
        }
    }
}

fn apply_material(hwnd: HWND, look: &Look) -> bool {
    let dark = BOOL(i32::from(look.is_dark()));
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            size_of_val(&dark) as u32,
        );
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            size_of_val(&corner) as u32,
        );
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    }

    let hwnd_id = hwnd.0 as isize;
    if look.material == Material::Glass && !look.is_black() {
        if let Some(g) = look.glass {
            rf_glass::set_look(g.to_params());
        }
        // Clear DWM backdrop behind HyperGlass so DXGI capture sees clean screen content.
        set_dwm_backdrop(hwnd, 1);
        if rf_glass::attach(hwnd_id, look.is_dark()) {
            return true;
        }
    } else {
        rf_glass::detach(hwnd_id);
    }

    // DWM fallback: 2 = Mica, 3 = Acrylic, 4 = Mica Alt, 1 = None.
    let backdrop_type: u32 = if look.is_black() {
        1
    } else {
        match look.material {
            Material::Mica => 2,
            Material::MicaAlt => 4,
            Material::Acrylic | Material::Glass => 3,
            Material::Solid => 1,
        }
    };
    set_dwm_backdrop(hwnd, backdrop_type);
    false
}

fn set_dwm_backdrop(hwnd: HWND, backdrop_type: u32) {
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop_type as *const _ as *const _,
            size_of::<u32>() as u32,
        );
    }
}

fn render_now() {
    APP.with(|cell| {
        if let Some(ctx) = cell.borrow_mut().as_mut() {
            ui::draw(&ctx.renderer, &mut ctx.state);
        }
    });
}

fn trigger_look_section(ctx: &mut Context, force_refresh: bool) {
    ctx.state.loading = true;
    ctx.state.error = None;
    let hwnd_raw = ctx.hwnd.0 as isize;
    let tx = ctx.tx.clone();
    wallpaper::look(tx, ctx.state.section, force_refresh, move || {
        unsafe {
            let _ = PostMessageW(
                Some(HWND(hwnd_raw as *mut _)),
                WM_APP_NEWS,
                WPARAM(0),
                LPARAM(0),
            );
        }
    });
}

fn handle_click(ctx: &mut Context, hit: Hit) {
    match hit {
        Hit::None | Hit::DragBar => {}
        Hit::MinBtn => unsafe {
            let _ = SendMessageW(ctx.hwnd, WM_SYSCOMMAND, Some(WPARAM(SC_MINIMIZE as usize)), None);
        },
        Hit::MaxBtn => unsafe {
            let cmd = if IsZoomed(ctx.hwnd).as_bool() {
                SC_RESTORE
            } else {
                SC_MAXIMIZE
            };
            let _ = SendMessageW(ctx.hwnd, WM_SYSCOMMAND, Some(WPARAM(cmd as usize)), None);
        },
        Hit::CloseBtn => unsafe {
            let _ = SendMessageW(ctx.hwnd, WM_SYSCOMMAND, Some(WPARAM(SC_CLOSE as usize)), None);
        },
        Hit::Section(sec) => {
            if ctx.state.section != sec {
                ctx.state.section = sec;
                ctx.state.scroll = 0.0;
                ctx.cfg.section = sec;
                config::save(&ctx.cfg);
                trigger_look_section(ctx, false);
            }
        }
        Hit::DailyToggle => {
            if ctx.state.daily == Some(ctx.state.section) {
                ctx.state.daily = None;
                ctx.cfg.daily = None;
                let _ = schedule::disable();
            } else {
                ctx.state.daily = Some(ctx.state.section);
                ctx.cfg.daily = Some(ctx.state.section);
                let _ = schedule::enable();
                let tx = ctx.tx.clone();
                let hwnd_raw = ctx.hwnd.0 as isize;
                let size = ctx.state.screen_size;
                wallpaper::daily(tx, ctx.state.section, size, move || unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut _)),
                        WM_APP_NEWS,
                        WPARAM(0),
                        LPARAM(0),
                    );
                });
            }
            config::save(&ctx.cfg);
        }
        Hit::RefreshBtn | Hit::RetryBtn => {
            trigger_look_section(ctx, true);
        }
        Hit::FolderBtn => {
            let folder = config::wallpapers_dir();
            unsafe {
                let _ = ShellExecuteW(
                    Some(ctx.hwnd),
                    w!("open"),
                    &HSTRING::from(folder.as_path()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    SW_SHOW,
                );
            }
        }
        Hit::Card(pick) => {
            ctx.state.applying = Some(pick.clone());
            ctx.state.error = None;
            ctx.state.status = Some(ctx.state.lang.applying().to_string());
            let tx = ctx.tx.clone();
            let hwnd_raw = ctx.hwnd.0 as isize;
            let size = ctx.state.screen_size;
            wallpaper::choose(tx, pick, size, move || unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut _)),
                    WM_APP_NEWS,
                    WPARAM(0),
                    LPARAM(0),
                );
            });
        }
    }
    ui::draw(&ctx.renderer, &mut ctx.state);
}

fn drain_news(ctx: &mut Context) {
    let mut needs_clear_timer = false;
    while let Ok(news) = ctx.rx.try_recv() {
        match news {
            News::Pictures(sec, pics) => {
                ctx.state.pictures.insert(sec, pics);
            }
            News::Current(pick) => {
                ctx.state.current = pick;
            }
            News::Thumb(pick, pixels) => {
                if let Ok(bmp) = ctx.renderer.upload_pbgra(pixels.w, pixels.h, &pixels.px) {
                    ctx.state.thumbs.insert(pick, bmp);
                }
            }
            News::Looked(sec, res) => {
                if sec == ctx.state.section {
                    ctx.state.loading = false;
                    ctx.state.error = res.err().map(|k| ctx.state.lang.translate_error(&k));
                }
            }
            News::Changed(pick, res) => {
                if ctx.state.applying.as_ref() == Some(&pick) {
                    ctx.state.applying = None;
                }
                match res {
                    Ok(()) => {
                        ctx.state.current = pick.clone();
                        ctx.state.error = None;
                        ctx.state.status = Some(if pick == Pick::Yours {
                            ctx.state.lang.restored().to_string()
                        } else {
                            ctx.state.lang.applied().to_string()
                        });
                        needs_clear_timer = true;
                    }
                    Err(k) => {
                        ctx.state.error = Some(ctx.state.lang.translate_error(&k));
                        ctx.state.status = None;
                    }
                }
            }
            News::Daily(res) => match res {
                Ok(true) => {
                    ctx.state.status = Some(ctx.state.lang.applied().to_string());
                    needs_clear_timer = true;
                }
                Ok(false) => {}
                Err(k) => {
                    ctx.state.error = Some(ctx.state.lang.translate_error(&k));
                }
            },
            News::Palette(rgb) => {
                ctx.state.palette_accent = Some(rgb);
            }
        }
    }
    if needs_clear_timer {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(
                Some(ctx.hwnd),
                TIMER_STATUS_CLEAR,
                3200,
                None,
            );
        }
    }
}

fn mouse_dip(hwnd: HWND, lp: LPARAM) -> (f32, f32) {
    let x = (lp.0 & 0xFFFF) as i16 as f32;
    let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
    let scale = (unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0).max(0.5);
    (x / scale, y / scale)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE => {
            if wp.0 != 0 {
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: (lp.0 & 0xFFFF) as i16 as i32,
                y: ((lp.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            let mut wr = RECT::default();
            unsafe {
                let _ = GetWindowRect(hwnd, &mut wr);
                let maximized = IsZoomed(hwnd).as_bool();
                if !maximized {
                    let b = 6;
                    let left = pt.x < wr.left + b;
                    let right = pt.x >= wr.right - b;
                    let top = pt.y < wr.top + b;
                    let bottom = pt.y >= wr.bottom - b;
                    match (left, right, top, bottom) {
                        (true, _, true, _) => return LRESULT(HTTOPLEFT as isize),
                        (_, true, true, _) => return LRESULT(HTTOPRIGHT as isize),
                        (true, _, _, true) => return LRESULT(HTBOTTOMLEFT as isize),
                        (_, true, _, true) => return LRESULT(HTBOTTOMRIGHT as isize),
                        (true, _, _, _) => return LRESULT(HTLEFT as isize),
                        (_, true, _, _) => return LRESULT(HTRIGHT as isize),
                        (_, _, true, _) => return LRESULT(HTTOP as isize),
                        (_, _, _, true) => return LRESULT(HTBOTTOM as isize),
                        _ => {}
                    }
                }
                let _ = ScreenToClient(hwnd, &mut pt);
                let scale = (GetDpiForWindow(hwnd) as f32 / 96.0).max(0.5);
                let dx = pt.x as f32 / scale;
                let dy = pt.y as f32 / scale;
                let is_drag = APP.with(|cell| {
                    cell.borrow()
                        .as_ref()
                        .is_some_and(|ctx| ctx.state.hit_test(dx, dy) == Hit::DragBar)
                });
                if is_drag {
                    return LRESULT(HTCAPTION as isize);
                }
                LRESULT(HTCLIENT as isize)
            }
        }
        WM_SIZE => {
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    let mut rc = RECT::default();
                    unsafe {
                        let _ = GetClientRect(hwnd, &mut rc);
                    }
                    let dpi = unsafe { GetDpiForWindow(hwnd) } as f32;
                    let w = (rc.right - rc.left).max(1) as u32;
                    let h = (rc.bottom - rc.top).max(1) as u32;
                    ctx.state.is_maximized = unsafe { IsZoomed(hwnd).as_bool() };
                    let _ = ctx.renderer.resize(w, h, dpi);
                    if !ctx.state.is_maximized {
                        let scale = (dpi / 96.0).max(0.5);
                        ctx.cfg.width = (w as f32 / scale).round() as i32;
                        ctx.cfg.height = (h as f32 / scale).round() as i32;
                    }
                    ui::draw(&ctx.renderer, &mut ctx.state);
                }
            });
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lp.0 as *const RECT) };
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_FRAMECHANGED,
                );
            }
            LRESULT(0)
        }
        WM_PAINT => {
            render_now();
            unsafe {
                let _ = ValidateRect(Some(hwnd), None);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_dip(hwnd, lp);
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    if !ctx.tracking_mouse {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        unsafe {
                            let _ = TrackMouseEvent(&mut tme);
                        }
                        ctx.tracking_mouse = true;
                    }
                    let next = ctx.state.hit_test(x, y);
                    if next != ctx.state.hover {
                        ctx.state.hover = next;
                        ui::draw(&ctx.renderer, &mut ctx.state);
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    ctx.tracking_mouse = false;
                    if ctx.state.hover != Hit::None {
                        ctx.state.hover = Hit::None;
                        ui::draw(&ctx.renderer, &mut ctx.state);
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_dip(hwnd, lp);
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    ctx.state.pressed = ctx.state.hit_test(x, y);
                    unsafe {
                        SetCapture(hwnd);
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (x, y) = mouse_dip(hwnd, lp);
            unsafe {
                let _ = ReleaseCapture();
            }
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    let hit = ctx.state.hit_test(x, y);
                    let pressed = std::mem::replace(&mut ctx.state.pressed, Hit::None);
                    if hit == pressed && hit != Hit::None {
                        handle_click(ctx, hit);
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp.0 >> 16) & 0xFFFF) as i16 as f32;
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    ctx.state.scroll_by(-delta * 0.65);
                    ui::draw(&ctx.renderer, &mut ctx.state);
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wp.0 as u16;
            if vk == VK_ESCAPE.0 {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                return LRESULT(0);
            }
            if vk == VK_F5.0 || vk == VK_R.0 {
                APP.with(|cell| {
                    if let Some(ctx) = cell.borrow_mut().as_mut() {
                        trigger_look_section(ctx, true);
                        ui::draw(&ctx.renderer, &mut ctx.state);
                    }
                });
                return LRESULT(0);
            }
            LRESULT(0)
        }
        WM_APP_NEWS => {
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    drain_news(ctx);
                    ui::draw(&ctx.renderer, &mut ctx.state);
                }
            });
            LRESULT(0)
        }
        WM_APP_LOOK => {
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().as_mut() {
                    let path = LOOK_PATH.get().and_then(|o| o.as_deref());
                    let args = CLI_ARGS.get();
                    let next = look::load_look(
                        path,
                        args.and_then(|a| a.theme.as_deref()),
                        args.and_then(|a| a.lang.as_deref()),
                    );
                    ctx.state.lang = Lang::from_code(&next.language);
                    let glass = apply_material(ctx.hwnd, &next);
                    ctx.state.glass_active = glass;
                    ctx.glass_pending = glass;
                    ctx.state.look = next;
                    ui::draw(&ctx.renderer, &mut ctx.state);
                }
            });
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            if wp.0 == SPI_SETDESKWALLPAPER.0 as usize {
                APP.with(|cell| {
                    if let Some(ctx) = cell.borrow_mut().as_mut() {
                        let tx = ctx.tx.clone();
                        let hwnd_raw = ctx.hwnd.0 as isize;
                        wallpaper::refresh_current_and_palette(tx, move || unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_raw as *mut _)),
                                WM_APP_NEWS,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        });
                    }
                });
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_TIMER => {
            if wp.0 == TIMER_STATUS_CLEAR {
                unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(
                        Some(hwnd),
                        TIMER_STATUS_CLEAR,
                    );
                }
                APP.with(|cell| {
                    if let Some(ctx) = cell.borrow_mut().as_mut() {
                        ctx.state.status = None;
                        ui::draw(&ctx.renderer, &mut ctx.state);
                    }
                });
            } else if wp.0 == TIMER_GLASS_CHECK {
                APP.with(|cell| {
                    if let Some(ctx) = cell.borrow_mut().as_mut()
                        && ctx.glass_pending
                    {
                        match rf_glass::state(hwnd.0 as isize) {
                            GlassState::Running => {
                                ctx.glass_pending = false;
                                ctx.state.glass_active = true;
                                ui::draw(&ctx.renderer, &mut ctx.state);
                            }
                            GlassState::Failed(_) | GlassState::Off => {
                                ctx.glass_pending = false;
                                ctx.state.glass_active = false;
                                set_dwm_backdrop(hwnd, 3);
                                ui::draw(&ctx.renderer, &mut ctx.state);
                            }
                            GlassState::Starting => {}
                        }
                    }
                });
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            rf_glass::detach(hwnd.0 as isize);
            APP.with(|cell| {
                if let Some(ctx) = cell.borrow_mut().take() {
                    config::save(&ctx.cfg);
                }
            });
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

fn main() {
    let args = Args::parse(std::env::args().skip(1));
    if args.uninstall {
        log::init();
        let _ = schedule::disable();
        return;
    }

    log::init();

    if args.daily {
        // Silent headless run triggered by the opt-in scheduled task: no window created.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let cfg = config::load();
        if let Some(section) = cfg.daily {
            let size = wallpaper::screen_size();
            let _ = wallpaper::daily_sync(section, size);
        }
        return;
    }

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let look_path = look::find_look_path();
    let initial_look = look::load_look(look_path.as_deref(), args.theme.as_deref(), args.lang.as_deref());
    let lang = Lang::from_code(&initial_look.language);
    let _ = LOOK_PATH.set(look_path.clone());
    let _ = CLI_ARGS.set(args);

    let cfg = config::load();
    let hinstance = unsafe { GetModuleHandleW(None).unwrap_or_default() };
    let class_name = w!("PerchWallsWindow");

    let wc = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: class_name,
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        ..Default::default()
    };
    unsafe {
        let _ = RegisterClassW(&wc);
    }

    let hwnd = match unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            class_name,
            w!("PerchWalls"),
            WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            cfg.width.clamp(680, 1920),
            cfg.height.clamp(460, 1200),
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    } {
        Ok(h) => h,
        Err(e) => {
            ::log::error!("CreateWindowExW failed: {e}");
            return;
        }
    };

    let dpi = unsafe { GetDpiForWindow(hwnd) } as f32;
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let renderer = match Renderer::new(
        hwnd,
        (rc.right - rc.left).max(1) as u32,
        (rc.bottom - rc.top).max(1) as u32,
        dpi,
    ) {
        Ok(r) => r,
        Err(e) => {
            ::log::error!("Renderer init failed: {e}");
            return;
        }
    };

    let glass_active = apply_material(hwnd, &initial_look);
    let (tx, rx) = unbounded();
    let screen_size = wallpaper::screen_size();

    let state = AppState {
        look: initial_look,
        lang,
        section: cfg.section,
        daily: cfg.daily,
        pictures: HashMap::new(),
        thumbs: HashMap::new(),
        current: Pick::Yours,
        applying: None,
        loading: true,
        error: None,
        status: None,
        palette_accent: None,
        screen_size,
        scroll: 0.0,
        max_scroll: 0.0,
        hover: Hit::None,
        pressed: Hit::None,
        hits: Vec::new(),
        grid_clip: ui::Rect::default(),
        header_h: 50.0,
        is_maximized: false,
        glass_active,
    };

    APP.with(|cell| {
        *cell.borrow_mut() = Some(Context {
            hwnd,
            renderer,
            state,
            tx,
            rx,
            cfg,
            tracking_mouse: false,
            glass_pending: glass_active,
        });
    });

    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(
            Some(hwnd),
            TIMER_GLASS_CHECK,
            400,
            None,
        );
    }

    if let Some(p) = look_path {
        let hwnd_raw = hwnd.0 as isize;
        look::spawn_watcher(p, move || {
            post_wakeup(HWND(hwnd_raw as *mut _), WM_APP_LOOK);
        });
    }

    APP.with(|cell| {
        if let Some(ctx) = cell.borrow_mut().as_mut() {
            trigger_look_section(ctx, false);
            if let Some(daily_sec) = ctx.state.daily {
                let tx = ctx.tx.clone();
                let hwnd_raw = ctx.hwnd.0 as isize;
                let size = ctx.state.screen_size;
                wallpaper::daily(tx, daily_sec, size, move || {
                    post_wakeup(HWND(hwnd_raw as *mut _), WM_APP_NEWS);
                });
            }
            ui::draw(&ctx.renderer, &mut ctx.state);
        }
    });

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
