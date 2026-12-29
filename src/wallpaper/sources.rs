//! Wallpaper sources: Bing Picture of the Day, Wallhaven (SFW), and Picsum/Unsplash.
//! Ported from PixelPerch (MIT, Rover1218).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::net::{Net, url_encode};

const BING: &str = "https://www.bing.com";
const BING_PAGES: [&str; 2] = ["idx=0&n=8", "idx=7&n=8"];
const WALLHAVEN: &str = "https://wallhaven.cc/api/v1/search";
const PICSUM: &str = "https://picsum.photos";
const PHOTOS: i64 = 24;
const DAYS: i64 = 30;
pub const THUMB: (u32, u32) = (320, 180);
const ENOUGH: (u32, u32) = (3840, 2160);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    #[default]
    Calm,
    Anime,
    Ghibli,
    Nature,
    Space,
    City,
    Minimal,
    Today,
    Photos,
}

pub const SECTIONS: [Section; 9] = [
    Section::Calm,
    Section::Anime,
    Section::Ghibli,
    Section::Nature,
    Section::Space,
    Section::City,
    Section::Minimal,
    Section::Today,
    Section::Photos,
];

impl Section {
    pub fn name(self) -> &'static str {
        match self {
            Section::Calm => "calm",
            Section::Anime => "anime",
            Section::Ghibli => "ghibli",
            Section::Nature => "nature",
            Section::Space => "space",
            Section::City => "city",
            Section::Minimal => "minimal",
            Section::Today => "today",
            Section::Photos => "photos",
        }
    }

    fn search(self) -> Option<(&'static str, &'static str)> {
        match self {
            Section::Calm => Some(("010", "landscape -women")),
            Section::Anime => Some(("010", "anime -women")),
            Section::Ghibli => Some(("010", "studio ghibli")),
            Section::Nature => Some(("100", "nature landscape -women")),
            Section::Space => Some(("100", "space -women")),
            Section::City => Some(("100", "cityscape -women")),
            Section::Minimal => Some(("100", "minimalism -women")),
            Section::Today | Section::Photos => None,
        }
    }

    pub fn changes_any_time(self) -> bool {
        self == Section::Today
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    pub id: String,
    pub title: String,
}

impl Picture {
    pub fn source_kind(&self) -> SourceKind {
        if self.id.starts_with("wh-") {
            SourceKind::Wallhaven
        } else if self.id.starts_with("ps-") {
            SourceKind::Picsum
        } else {
            SourceKind::Bing
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Bing,
    Wallhaven,
    Picsum,
}

fn safe_id(id: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let known = ["OHR.", "wh-", "ps-"].iter().any(|p| id.starts_with(p));
    known && id.len() <= 120 && id.chars().all(plain) && !id.contains("..")
}

fn picture(id: String, title: &str) -> Option<Picture> {
    safe_id(&id).then(|| Picture {
        id,
        title: title.trim().to_string(),
    })
}

fn list<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key).and_then(Value::as_array).into_iter().flatten()
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn parse_bing(v: &Value) -> Vec<Picture> {
    list(v, "images")
        .filter_map(|i| {
            picture(
                text(i, "urlbase").strip_prefix("/th?id=")?.to_string(),
                text(i, "title"),
            )
        })
        .collect()
}

fn parse_wallhaven(v: &Value) -> (Vec<Picture>, i64) {
    let one = |i: &Value| {
        let ext = match text(i, "file_type") {
            "image/jpeg" => "jpg",
            "image/png" => "png",
            _ => return None,
        };
        let id = text(i, "id");
        let plain = id.len() >= 4 && id.chars().all(|c| c.is_ascii_alphanumeric());
        (plain && text(i, "purity") == "sfw").then(|| picture(format!("wh-{id}-{ext}"), ""))?
    };
    let pages = v
        .pointer("/meta/last_page")
        .and_then(Value::as_i64)
        .unwrap_or(1);
    (list(v, "data").filter_map(one).collect(), pages.clamp(1, DAYS))
}

fn parse_picsum(v: &Value) -> Vec<Picture> {
    let one = |i: &Value| {
        let wide = i.get("width")?.as_u64()? > i.get("height")?.as_u64()?;
        let id: u32 = text(i, "id").parse().ok()?;
        wide.then(|| picture(format!("ps-{id}"), &format!("Photo by {}", text(i, "author"))))?
    };
    v.as_array().into_iter().flatten().filter_map(one).collect()
}

fn once_each(all: Vec<Picture>) -> Vec<Picture> {
    let mut out: Vec<Picture> = Vec::new();
    for p in all {
        if !out.iter().any(|o| o.id == p.id) {
            out.push(p);
        }
    }
    out
}

fn page_of(day: i64, pages: i64) -> (i64, usize) {
    (1 + day.rem_euclid(pages), day.div_euclid(pages).max(0) as usize)
}

fn ratio((w, h): (u32, u32)) -> &'static str {
    match w as f32 / h.max(1) as f32 {
        r if r < 1.0 => "9x16",
        r if r > 2.0 => "21x9",
        _ => "16x9",
    }
}

fn wallhaven_search(kind: &str, query: &str, page: i64, size: (u32, u32)) -> String {
    let (w, h) = (size.0.min(ENOUGH.0), size.1.min(ENOUGH.1));
    let (q, shape) = (url_encode(query), ratio(size));
    format!(
        "{WALLHAVEN}?q={q}&categories={kind}&purity=100&sorting=favorites&atleast={w}x{h}&ratios={shape}&page={page}"
    )
}

pub fn fetch(
    net: &Net,
    section: Section,
    day: i64,
    size: (u32, u32),
) -> windows::core::Result<Vec<Picture>> {
    if let Some((kind, query)) = section.search() {
        let ask = |page| {
            Ok::<_, windows::core::Error>(
                net.json(&wallhaven_search(kind, query, page, size))?
                    .as_ref()
                    .map(parse_wallhaven),
            )
        };
        let (page, mut round) = page_of(day, DAYS);
        let Some((mut pictures, pages)) = ask(page)? else {
            return Ok(Vec::new());
        };
        if pages < DAYS {
            let (right, r) = page_of(day, pages);
            round = r;
            if right != page {
                pictures = ask(right)?.map(|(p, _)| p).unwrap_or_default();
            }
        }
        let n = pictures.len().max(1);
        pictures.rotate_left(round % n);
        return Ok(once_each(pictures));
    }
    if section == Section::Photos {
        let url = format!("{PICSUM}/v2/list?page={}&limit={PHOTOS}", page_of(day, DAYS).0);
        return Ok(net.json(&url)?.as_ref().map(parse_picsum).unwrap_or_default());
    }
    let mut all = Vec::new();
    for page in BING_PAGES {
        let url = format!("{BING}/HPImageArchive.aspx?format=js&{page}&mkt=en-US");
        all.extend(net.json(&url)?.as_ref().map(parse_bing).unwrap_or_default());
    }
    Ok(once_each(all))
}

pub fn address(id: &str, (w, h): (u32, u32), small: bool) -> Option<String> {
    if !safe_id(id) {
        return None;
    }
    let (w, h) = if small { THUMB } else { (w, h) };
    if let Some(rest) = id.strip_prefix("wh-") {
        let (name, ext) = rest.split_once('-')?;
        let folder = name.get(..2)?;
        return Some(match small {
            true => format!("https://th.wallhaven.cc/lg/{folder}/{name}.jpg"),
            false => format!("https://w.wallhaven.cc/full/{folder}/wallhaven-{name}.{ext}"),
        });
    }
    if let Some(n) = id.strip_prefix("ps-") {
        return Some(format!("{PICSUM}/id/{n}/{w}/{h}.jpg"));
    }
    Some(format!("{BING}/th?id={id}_UHD.jpg&w={w}&h={h}&rs=1&c=4"))
}

pub fn is_picture(bytes: &[u8]) -> bool {
    bytes.len() > 1024
        && (bytes.starts_with(&[0xFF, 0xD8, 0xFF]) || bytes.starts_with(b"\x89PNG\r\n\x1a\n"))
}

pub fn file_name(id: &str, (w, h): (u32, u32)) -> String {
    format!("{id}_{w}x{h}.jpg")
}

pub fn id_of_file(name: &str) -> Option<&str> {
    let id = name.strip_suffix(".jpg")?.rsplit_once('_')?.0;
    safe_id(id).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HD: (u32, u32) = (1920, 1080);

    #[test]
    fn parses_bing_and_rejects_traversal() {
        let got = parse_bing(&json!({ "images": [
            { "urlbase": "/th?id=OHR.OldTown_EN-US123", "title": " An old town " },
            { "urlbase": "/th?id=OHR.../../evil", "title": "x" },
            { "urlbase": "https://elsewhere/OHR.A_1" }
        ]}));
        assert_eq!(
            got,
            [Picture {
                id: "OHR.OldTown_EN-US123".into(),
                title: "An old town".into()
            }]
        );
    }

    #[test]
    fn parses_wallhaven_sfw_only() {
        let (got, pages) = parse_wallhaven(&json!({ "meta": { "last_page": 12 }, "data": [
            { "id": "ly9qzq", "file_type": "image/jpeg", "purity": "sfw" },
            { "id": "9mjoy1", "file_type": "image/png", "purity": "sfw" },
            { "id": "aaaaaa", "file_type": "image/png", "purity": "sketchy" },
            { "id": "../../x", "file_type": "image/png", "purity": "sfw" },
            { "id": "bbbbbb", "file_type": "video/mp4", "purity": "sfw" }
        ]}));
        assert_eq!(
            got.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["wh-ly9qzq-jpg", "wh-9mjoy1-png"]
        );
        assert_eq!(pages, 12);
    }

    #[test]
    fn parses_picsum_wide_only() {
        let got = parse_picsum(&json!([
            { "id": "1015", "author": "Someone", "width": 6000, "height": 4000 },
            { "id": "7", "author": "Other", "width": 3000, "height": 4000 },
            { "id": "x/..", "author": "Other", "width": 6000, "height": 4000 }
        ]));
        assert_eq!(
            got,
            [Picture {
                id: "ps-1015".into(),
                title: "Photo by Someone".into()
            }]
        );
    }

    #[test]
    fn builds_expected_service_urls() {
        assert_eq!(
            address("wh-ly9qzq-png", HD, false).unwrap(),
            "https://w.wallhaven.cc/full/ly/wallhaven-ly9qzq.png"
        );
        assert_eq!(
            address("wh-ly9qzq-png", HD, true).unwrap(),
            "https://th.wallhaven.cc/lg/ly/ly9qzq.jpg"
        );
        assert_eq!(
            address("ps-1015", HD, false).unwrap(),
            "https://picsum.photos/id/1015/1920/1080.jpg"
        );
        assert!(address("OHR.a/../b", HD, false).is_none());
    }

    #[test]
    fn file_name_round_trips_id() {
        for id in ["OHR.OldTown_EN-US123", "wh-ly9qzq-jpg", "ps-1015"] {
            assert_eq!(id_of_file(&file_name(id, HD)), Some(id));
        }
        assert_eq!(id_of_file("yours-1-0.jpg"), None);
    }
}
