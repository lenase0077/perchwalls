//! Wallpaper manager: fetches daily section lists & thumbnails, caches cuts at monitor size,
//! backs up the user's original wallpaper ("Yours"), applies changes safely, and cleans unused files.
//! Ported from PixelPerch (MIT, Rover1218).

pub mod colours;
pub mod desk;
pub mod sources;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;
use serde::{Deserialize, Serialize};

use crate::config;
use crate::dates::Day;
use crate::image::{decode_pixels, save_cut};
use crate::log;
use crate::monitors;
use crate::net::{self, Net};
use desk::Slot;
use sources::{Picture, SECTIONS, Section, THUMB};

static JOB: Mutex<()> = Mutex::new(());
static GENERATION: AtomicU64 = AtomicU64::new(0);

const SETTLE: Duration = Duration::from_secs(10);
const SETTLE_STEP: Duration = Duration::from_millis(50);
const YOURS: &str = "yours-";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pick {
    Yours,
    Picture(String),
}

pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

pub enum News {
    Pictures(Section, Vec<Picture>),
    Current(Pick),
    Thumb(Pick, Pixels),
    Looked(Section, Result<(), String>),
    Changed(Pick, Result<(), String>),
    Daily(Result<bool, String>),
    Palette(colours::Rgb),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    yours: Vec<(String, String)>,
    daily: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Listed {
    day: i64,
    pictures: Vec<Picture>,
}

fn dir() -> PathBuf {
    config::wallpapers_dir()
}

fn list_file(s: Section) -> String {
    format!("list-{}.json", s.name())
}

fn read_json<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    std::fs::read(dir().join(name))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn read_kept() -> Result<Kept, String> {
    let bytes = match std::fs::read(dir().join("kept.json")) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Kept::default()),
        Err(e) => {
            log::debug(&format!("kept.json: {e}"));
            return Err("not_kept".into());
        }
    };
    serde_json::from_slice(&bytes).map_err(|e| {
        log::debug(&format!("kept.json: {e}"));
        "not_kept".into()
    })
}

fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let part = path.with_extension("part");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, path)
}

fn write_json<T: Serialize>(name: &str, v: &T) -> std::io::Result<()> {
    write_whole(&dir().join(name), &serde_json::to_vec(v)?)
}

pub fn screen_size() -> (u32, u32) {
    monitors::largest_screen_size()
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

fn in_ours(p: &Path, folder: &Path) -> bool {
    p.parent().is_some_and(|d| same_path(d, folder))
}

fn ours(path: &str, folder: &Path) -> Option<String> {
    let p = Path::new(path);
    if !in_ours(p, folder) {
        return None;
    }
    sources::id_of_file(p.file_name()?.to_str()?).map(str::to_string)
}

fn current(slots: &[Slot], folder: &Path) -> Pick {
    slots
        .iter()
        .find_map(|s| ours(&s.path, folder))
        .map_or(Pick::Yours, Pick::Picture)
}

fn copy_ext(path: &Path) -> String {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if (2..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        ext
    } else {
        "jpg".into()
    }
}

fn windows_copy() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
        .join(r"Microsoft\Windows\Themes\TranscodedWallpaper")
}

fn is_new_own(s: &Slot, kept: &Kept, folder: &Path) -> bool {
    if s.path.is_empty() {
        return !kept
            .yours
            .iter()
            .any(|(screen, f)| *screen == s.screen || !f.is_empty());
    }
    let p = Path::new(&s.path);
    let is_copy = in_ours(p, folder)
        && p.file_name()
            .is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with(YOURS));
    !is_copy && ours(&s.path, folder).is_none()
}

fn with_own(kept: &Kept, screen: &str, file: String) -> Kept {
    let others = kept.yours.iter().filter(|(s, _)| s != screen).cloned();
    Kept {
        yours: others.chain([(screen.to_string(), file)]).collect(),
        ..kept.clone()
    }
}

fn keep_yours(slots: &[Slot], kept: &Kept) -> std::io::Result<Kept> {
    let folder = dir();
    let new: Vec<&Slot> = slots.iter().filter(|s| is_new_own(s, kept, &folder)).collect();
    if new.is_empty() {
        return Ok(kept.clone());
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut next = kept.clone();
    for (i, s) in new.into_iter().enumerate() {
        if s.path.is_empty() {
            next = with_own(&next, &s.screen, String::new());
            continue;
        }
        let mut name = format!("{YOURS}{stamp}-{i}.{}", copy_ext(Path::new(&s.path)));
        if std::fs::copy(&s.path, folder.join(&name)).is_err() {
            name = format!("{YOURS}{stamp}-{i}.jpg");
            std::fs::copy(windows_copy(), folder.join(&name))?;
        }
        next = with_own(&next, &s.screen, name);
    }
    write_json("kept.json", &next)?;
    Ok(next)
}

fn can_go(name: &str, slots: &[Slot], elsewhere: &[String], folder: &Path) -> bool {
    let known = !slots.is_empty() && slots.iter().all(|s| !s.screen.is_empty() && !s.path.is_empty());
    let shown = slots
        .iter()
        .map(|s| &s.path)
        .chain(elsewhere)
        .any(|p| same_path(Path::new(p), &folder.join(name)));
    known && !shown && (sources::id_of_file(name).is_some() || name.ends_with(".part"))
}

fn tidy(slots: &[Slot]) {
    let folder = dir();
    let remove = |d: &Path, can_remove: &dyn Fn(&str) -> bool| {
        for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
            if f.path().is_file() && can_remove(&f.file_name().to_string_lossy()) {
                let _ = std::fs::remove_file(f.path());
            }
        }
    };
    let listed: Vec<String> = SECTIONS
        .iter()
        .flat_map(|s| read_json::<Listed>(&list_file(*s)).pictures)
        .map(|p| format!("{}.jpg", p.id))
        .collect();
    remove(&folder.join("small"), &|name| {
        !name.ends_with(".part") && !listed.iter().any(|l| l == name)
    });
    let elsewhere = desk::on_virtual_desktops();
    remove(&folder, &|name| can_go(name, slots, &elsewhere, &folder));
}

fn fetched(net: &Net, id: &str, size: (u32, u32), small: bool) -> Result<Vec<u8>, String> {
    let url = sources::address(id, size, small).ok_or("offline")?;
    let got = net.bytes(&url).map_err(|e| {
        log::debug(&format!("wallpaper download failed: {:#010x}", e.code().0));
        "offline".to_string()
    })?;
    got.filter(|b| sources::is_picture(b))
        .ok_or_else(|| "offline".to_string())
}

fn full_file(net: &Net, id: &str, size: (u32, u32)) -> Result<PathBuf, String> {
    let file = dir().join(sources::file_name(id, size));
    if file.exists() {
        return Ok(file);
    }
    let bytes = fetched(net, id, size, false)?;
    let part = file.with_extension("part");
    save_cut(&bytes, size, &part).map_err(|e| {
        log::debug(&format!("cutting wallpaper failed: {:#010x}", e.code().0));
        "save".to_string()
    })?;
    std::fs::rename(&part, &file).map_err(|e| format!("{e}"))?;
    Ok(file)
}

fn small_file(id: &str) -> PathBuf {
    dir().join("small").join(format!("{id}.jpg"))
}

fn send_thumb(tx: &Sender<News>, pick: Pick, path: &Path) {
    if let Some((w, h, px)) = std::fs::read(path)
        .ok()
        .and_then(|b| decode_pixels(&b, THUMB.0).ok())
    {
        let _ = tx.send(News::Thumb(pick, Pixels { w, h, px }));
    }
}

/// Loads cached items for `section`, optionally fetching fresh lists and missing thumbnails.
/// Cancels thumbnail streaming automatically if the user switches sections.
pub fn look(tx: Sender<News>, section: Section, force_refresh: bool, notify_hwnd: impl Fn() + Send + 'static) {
    let my_gen = GENERATION.fetch_add(1, Ordering::AcqRel) + 1;
    net::spawn("wallpapers", move || {
        let known: Listed = read_json(&list_file(section));
        let _ = tx.send(News::Pictures(section, known.pictures.clone()));
        let kept: Kept = read_json("kept.json");
        let slots = desk::now().unwrap_or_default();
        let now = current(&slots, &dir());
        let copy = kept
            .yours
            .iter()
            .find(|(_, f)| !f.is_empty())
            .map(|(_, f)| dir().join(f));
        let own = match now {
            Pick::Yours => slots
                .iter()
                .find(|s| !s.path.is_empty())
                .map(|s| PathBuf::from(&s.path))
                .or(copy),
            Pick::Picture(_) => copy,
        };
        let _ = tx.send(News::Current(now));
        notify_hwnd();

        if let Some(path) = own {
            send_thumb(&tx, Pick::Yours, &path);
            notify_hwnd();
        }
        if let Some(rgb) = colours::current_desktop_accent() {
            let _ = tx.send(News::Palette(rgb));
            notify_hwnd();
        }

        for p in &known.pictures {
            if GENERATION.load(Ordering::Acquire) != my_gen {
                return;
            }
            let sfile = small_file(&p.id);
            if sfile.exists() {
                send_thumb(&tx, Pick::Picture(p.id.clone()), &sfile);
                notify_hwnd();
            }
        }

        let res = look_for_new(&tx, section, &known, force_refresh, my_gen, &notify_hwnd);
        let _ = tx.send(News::Looked(section, res));
        notify_hwnd();
    });
}

pub fn refresh_current_and_palette(tx: Sender<News>, notify_hwnd: impl Fn() + Send + 'static) {
    net::spawn("wall-current", move || {
        let slots = desk::now().unwrap_or_default();
        if !slots.is_empty() {
            let _ = tx.send(News::Current(current(&slots, &dir())));
        }
        if let Some(rgb) = colours::current_desktop_accent() {
            let _ = tx.send(News::Palette(rgb));
        }
        notify_hwnd();
    });
}

fn todays(
    net: &Net,
    section: Section,
    size: (u32, u32),
    force: bool,
) -> Result<Listed, String> {
    let day = Day::today().number();
    let known: Listed = read_json(&list_file(section));
    if !force && known.day == day && !known.pictures.is_empty() && !section.changes_any_time() {
        return Ok(known);
    }
    let got = sources::fetch(net, section, day, size).map_err(|e| {
        log::debug(&format!("wallpaper list failed: {:#010x}", e.code().0));
        "offline"
    })?;
    if got.is_empty() {
        return Err("offline".into());
    }
    let new = Listed { day, pictures: got };
    if let Err(e) = write_json(&list_file(section), &new) {
        log::debug(&format!("wallpaper list not saved: {e}"));
    }
    Ok(new)
}

fn look_for_new(
    tx: &Sender<News>,
    section: Section,
    known: &Listed,
    force: bool,
    my_gen: u64,
    notify_hwnd: &impl Fn(),
) -> Result<(), String> {
    let net = Net::new().map_err(|_| "offline")?;
    let new = todays(&net, section, screen_size(), force)?;
    if GENERATION.load(Ordering::Acquire) != my_gen {
        return Ok(());
    }
    if new.pictures != known.pictures {
        let _ = tx.send(News::Pictures(section, new.pictures.clone()));
        notify_hwnd();
    }
    for p in &new.pictures {
        if GENERATION.load(Ordering::Acquire) != my_gen {
            return Ok(());
        }
        let small = small_file(&p.id);
        if small.exists() {
            if !known.pictures.contains(p) {
                send_thumb(tx, Pick::Picture(p.id.clone()), &small);
                notify_hwnd();
            }
            continue;
        }
        let got = fetched(&net, &p.id, THUMB, true)
            .and_then(|b| write_whole(&small, &b).map_err(|e| e.to_string()));
        match got {
            Ok(()) => {
                send_thumb(tx, Pick::Picture(p.id.clone()), &small);
                notify_hwnd();
            }
            Err(e) => log::debug(&e),
        }
    }
    let _one = JOB.lock().unwrap_or_else(|e| e.into_inner());
    tidy(&desk::now().unwrap_or_default());
    Ok(())
}

fn settled(done: impl Fn(&[Slot]) -> bool, now: impl Fn() -> Vec<Slot>, limit: Duration) -> bool {
    let start = Instant::now();
    loop {
        if done(&now()) {
            return true;
        }
        if start.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(SETTLE_STEP);
    }
}

fn all_show(slots: &[Slot], file: &Path) -> bool {
    !slots.is_empty() && slots.iter().all(|s| same_path(Path::new(&s.path), file))
}

fn desk_now() -> Vec<Slot> {
    desk::now().unwrap_or_default()
}

fn put_up(net: &Net, id: &str, size: (u32, u32)) -> Result<Kept, String> {
    let file = full_file(net, id, size)?;
    let slots = desk::now().map_err(|_| "not_set")?;
    let kept = keep_yours(&slots, &read_kept()?).map_err(|e| {
        log::debug(&format!("keeping old wallpaper failed: {e}"));
        "not_kept"
    })?;
    desk::set_all(&file.to_string_lossy()).map_err(|e| {
        log::debug(&format!("setting wallpaper failed: {:#010x}", e.code().0));
        "not_set"
    })?;
    settled(|s| all_show(s, &file), desk_now, SETTLE)
        .then_some(kept)
        .ok_or_else(|| "not_set".into())
}

fn own_slots(kept: &Kept, now: &[Slot], folder: &Path) -> Vec<Slot> {
    let full = |f: &str| {
        if f.is_empty() {
            String::new()
        } else {
            folder.join(f).to_string_lossy().into_owned()
        }
    };
    let any = kept
        .yours
        .iter()
        .find(|(_, f)| !f.is_empty())
        .map_or("", |(_, f)| f);
    let of = |screen: &str| {
        kept.yours
            .iter()
            .find(|(s, _)| s == screen)
            .map_or(any, |(_, f)| f)
    };
    now.iter()
        .map(|s| Slot {
            screen: s.screen.clone(),
            path: full(of(&s.screen)),
        })
        .collect()
}

fn put_back() -> Result<(), String> {
    let kept = read_kept()?;
    if kept.yours.is_empty() {
        return Err("no_yours".into());
    }
    let slots = own_slots(&kept, &desk_now(), &dir());
    desk::set_each(&slots).map_err(|_| "not_set".to_string())?;
    let shows = |now: &[Slot], s: &Slot| {
        now.iter()
            .any(|n| n.screen == s.screen && same_path(Path::new(&n.path), Path::new(&s.path)))
    };
    let folder = dir();
    let done = |now: &[Slot]| {
        let mut own = slots.iter().filter(|s| !s.path.is_empty()).peekable();
        !now.is_empty()
            && if own.peek().is_some() {
                own.all(|s| shows(now, s))
            } else {
                current(now, &folder) == Pick::Yours
            }
    };
    settled(done, desk_now, SETTLE)
        .then_some(())
        .ok_or_else(|| "not_set".into())
}

fn after_change(tx: &Sender<News>) {
    let slots = desk_now();
    if !slots.is_empty() {
        let _ = tx.send(News::Current(current(&slots, &dir())));
        tidy(&slots);
    }
    if let Some(rgb) = colours::current_desktop_accent() {
        let _ = tx.send(News::Palette(rgb));
    }
}

pub fn choose(
    tx: Sender<News>,
    pick: Pick,
    size: (u32, u32),
    notify_hwnd: impl Fn() + Send + 'static,
) {
    net::spawn("wallpaper-set", move || {
        let _one = JOB.lock().unwrap_or_else(|e| e.into_inner());
        let done = match &pick {
            Pick::Yours => put_back(),
            Pick::Picture(id) => Net::new()
                .map_err(|_| "offline".to_string())
                .and_then(|net| put_up(&net, id, size).map(|_| ())),
        };
        if done.is_ok() {
            after_change(&tx);
        }
        let _ = tx.send(News::Changed(pick, done));
        notify_hwnd();
    });
}

pub fn daily(
    tx: Sender<News>,
    section: Section,
    size: (u32, u32),
    notify_hwnd: impl Fn() + Send + 'static,
) {
    net::spawn("wallpaper-daily", move || {
        let _one = JOB.lock().unwrap_or_else(|e| e.into_inner());
        let done = put_up_todays(section, size).inspect_err(|e| log::debug(e));
        if done == Ok(true) {
            after_change(&tx);
        }
        let _ = tx.send(News::Daily(done));
        notify_hwnd();
    });
}

pub fn daily_sync(section: Section, size: (u32, u32)) -> Result<bool, String> {
    let _one = JOB.lock().unwrap_or_else(|e| e.into_inner());
    put_up_todays(section, size).inspect_err(|e| log::debug(e))
}

fn put_up_todays(section: Section, size: (u32, u32)) -> Result<bool, String> {
    let net = Net::new().map_err(|_| "offline")?;
    let listed = todays(&net, section, size, false)?;
    let first = listed.pictures.first().ok_or("offline")?;
    if read_kept()?.daily == first.id {
        return Ok(false);
    }
    let kept = put_up(&net, &first.id, size)?;
    write_json(
        "kept.json",
        &Kept {
            daily: first.id.clone(),
            ..kept
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: &str = r"C:\Users\me\AppData\Roaming\PerchWalls\wallpapers";

    fn slot(path: &str) -> Slot {
        Slot {
            screen: "A".into(),
            path: path.into(),
        }
    }

    #[test]
    fn recognises_our_wallpapers() {
        let folder = Path::new(FOLDER);
        let p = r"c:\users\me\appdata\roaming\perchwalls\wallpapers\OHR.OldTown_EN-US123_1920x1080.jpg";
        assert_eq!(
            current(&[slot(p)], folder),
            Pick::Picture("OHR.OldTown_EN-US123".into())
        );
        assert_eq!(current(&[slot(r"D:\other.jpg")], folder), Pick::Yours);
        assert_eq!(current(&[], folder), Pick::Yours);
    }

    #[test]
    fn never_deletes_active_or_yours_backup() {
        let folder = Path::new(FOLDER);
        let shown = [slot(
            r"C:\Users\me\AppData\Roaming\PerchWalls\wallpapers\wh-ly9qzq-jpg_1920x1080.jpg",
        )];
        assert!(!can_go("wh-ly9qzq-jpg_1920x1080.jpg", &shown, &[], folder));
        assert!(can_go("OHR.Old_EN-US1_1920x1080.jpg", &shown, &[], folder));
        assert!(!can_go("yours-1-0.jpg", &shown, &[], folder));
        assert!(!can_go("kept.json", &shown, &[], folder));
    }

    #[test]
    fn settles_when_desktop_updates() {
        let asked = std::cell::Cell::new(0);
        let slow = || {
            asked.set(asked.get() + 1);
            vec![slot(if asked.get() < 3 {
                r"D:\old.jpg"
            } else {
                r"D:\NEW.jpg"
            })]
        };
        assert!(settled(
            |s| all_show(s, Path::new(r"D:\new.jpg")),
            slow,
            Duration::from_secs(2)
        ));
        assert_eq!(asked.get(), 3);
    }
}
