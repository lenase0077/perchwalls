//! Privacy-first HTTP client using WinRT HttpClient (no cookies, no web cache, capped reads).
//! Adapted from PixelPerch (MIT, Rover1218).

use windows::Foundation::Uri;
use windows::Storage::Streams::{DataReader, InputStreamOptions};
use windows::Web::Http::Filters::{
    HttpBaseProtocolFilter, HttpCacheReadBehavior, HttpCacheWriteBehavior, HttpCookieUsageBehavior,
};
use windows::Web::Http::{HttpClient, HttpCompletionOption};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{HSTRING, Result};

use crate::log;

const USER_AGENT: &str = "PerchWalls/0.1 (rustyfiles add-on)";
const MAX_BYTES: u32 = 40 * 1024 * 1024;
const MAX_JSON: u32 = 4 * 1024 * 1024;
const PIECE: u32 = 64 * 1024;

fn parse_json(body: &[u8]) -> Option<serde_json::Value> {
    serde_json::from_slice(body.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(body)).ok()
}

pub struct Net(HttpClient);

impl Net {
    pub fn new() -> Result<Net> {
        let filter = HttpBaseProtocolFilter::new()?;
        filter.SetAllowUI(false)?;
        filter.SetAutomaticDecompression(false)?;
        filter.SetCookieUsageBehavior(HttpCookieUsageBehavior::NoCookies)?;
        let cache = filter.CacheControl()?;
        cache.SetReadBehavior(HttpCacheReadBehavior::NoCache)?;
        cache.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
        let client = HttpClient::Create(&filter)?;
        client
            .DefaultRequestHeaders()?
            .UserAgent()?
            .TryParseAdd(&HSTRING::from(USER_AGENT))?;
        Ok(Net(client))
    }

    pub fn json(&self, url: &str) -> Result<Option<serde_json::Value>> {
        let Some(body) = self.bytes_up_to(url, MAX_JSON)? else {
            return Ok(None);
        };
        Ok(parse_json(&body))
    }

    pub fn bytes(&self, url: &str) -> Result<Option<Vec<u8>>> {
        self.bytes_up_to(url, MAX_BYTES)
    }

    pub fn bytes_up_to(&self, url: &str, most: u32) -> Result<Option<Vec<u8>>> {
        let resp = self
            .0
            .GetWithOptionAsync(
                &Uri::CreateUri(&HSTRING::from(url))?,
                HttpCompletionOption::ResponseHeadersRead,
            )?
            .join()?;
        if !resp.IsSuccessStatusCode()? {
            return Ok(None);
        }
        let said = resp
            .Content()?
            .Headers()?
            .ContentLength()
            .ok()
            .and_then(|n| n.Value().ok());
        if said.is_some_and(|n| n > u64::from(most)) {
            return Ok(None);
        }
        let stream = resp.Content()?.ReadAsInputStreamAsync()?.join()?;
        let reader = DataReader::CreateDataReader(&stream)?;
        reader.SetInputStreamOptions(InputStreamOptions::Partial)?;
        read_capped(
            || {
                let n = reader.LoadAsync(PIECE)?.join()?;
                let mut piece = vec![0u8; n as usize];
                reader.ReadBytes(&mut piece)?;
                Ok(piece)
            },
            most,
        )
    }
}

fn read_capped(mut next: impl FnMut() -> Result<Vec<u8>>, most: u32) -> Result<Option<Vec<u8>>> {
    let mut out = Vec::new();
    loop {
        let piece = next()?;
        if piece.is_empty() {
            return Ok(Some(out));
        }
        out.extend_from_slice(&piece);
        if out.len() > most as usize {
            return Ok(None);
        }
    }
}

/// Spawns a COM-initialized (MTA) worker thread for network/WIC jobs.
pub fn spawn(name: &str, job: impl FnOnce() + Send + 'static) {
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        job();
    });
    if let Err(e) = spawned {
        log::debug(&format!("{name} thread failed: {e}"));
    }
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_handles_bom() {
        assert_eq!(parse_json(b"{\"a\":1}"), Some(serde_json::json!({"a": 1})));
        assert_eq!(parse_json(b"\xEF\xBB\xBF[1,2]"), Some(serde_json::json!([1, 2])));
        assert_eq!(parse_json(b"nope"), None);
    }

    #[test]
    fn capped_read_stops_early() {
        let mut asked = 0;
        let got = read_capped(
            || {
                asked += 1;
                Ok(vec![1u8; 4])
            },
            10,
        );
        assert_eq!(got.unwrap(), None);
        assert_eq!(asked, 3);
    }

    #[test]
    fn percent_encodes_queries() {
        assert_eq!(url_encode("landscape -women"), "landscape%20-women");
    }
}
