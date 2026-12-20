use reqwest::{
    Url,
    blocking::Client,
    header::{ACCEPT, ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_TYPE, HeaderMap},
};
use std::{
    io::{BufRead, IsTerminal, Read},
    net::{Ipv4Addr, ToSocketAddrs},
    time::{Duration, Instant},
};
mod extract;
const LIMIT: u64 = 65536;
const TIMEOUT: Duration = Duration::from_secs(5);
type Result<T> = std::result::Result<T, String>;

fn endpoint(raw: &str) -> Result<Url> {
    let invalid = "Use a public HTTPS hostname without credentials or fragments.";
    if !raw.is_ascii() || raw.bytes().any(|c| c <= 32 || c == 127) || raw.contains(['\\', '#']) {
        return Err(invalid.into());
    }
    let authority = raw
        .strip_prefix("https://")
        .ok_or(invalid)?
        .split(['/', '?'])
        .next()
        .ok_or(invalid)?;
    let host = authority.strip_suffix(":443").unwrap_or(authority);
    if host.parse::<Ipv4Addr>().is_ok()
        || host.len() > 253
        || !host.contains('.')
        || host.split('.').any(|part| {
            part.is_empty()
                || part.len() > 63
                || part.starts_with('-')
                || part.ends_with('-')
                || !part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return Err(invalid.into());
    }
    let url = Url::parse(raw).map_err(|_| invalid)?;
    if !url.host_str().is_some_and(|h| h.eq_ignore_ascii_case(host)) {
        return Err(invalid.into());
    }
    Ok(url)
}
fn public(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !matches!(a, 0 | 10 | 127 | 224..=255)
        && !matches!(
            (a, b),
            (100, 64..=127) | (169, 254) | (172, 16..=31) | (192, 168) | (198, 18..=19)
        )
        && !matches!(
            (a, b, c),
            (192, 0, 0 | 2) | (192, 88, 99) | (198, 51, 100) | (203, 0, 113)
        )
}
fn page(status: u16, headers: &HeaderMap, reader: impl Read) -> Result<(String, bool)> {
    if status != 200 {
        return Err(format!("HTTP {status}. Redirects disabled."));
    }
    let mime = headers
        .get(CONTENT_TYPE)
        .and_then(|s| s.to_str().ok())
        .and_then(|s| s.split(';').next())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !matches!(mime.as_str(), "text/plain" | "text/html")
        || headers.get_all(CONTENT_TYPE).iter().count() != 1
        || headers
            .get_all(CONTENT_ENCODING)
            .iter()
            .any(|s| !s.as_bytes().eq_ignore_ascii_case(b"identity"))
    {
        return Err("Only uncompressed text and HTML supported.".into());
    }
    let mut bytes = Vec::new();
    reader
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Page read failed.")?;
    if bytes.len() > LIMIT as usize {
        return Err("Page exceeds 64 KiB.".into());
    }
    Ok((
        String::from_utf8_lossy(&bytes).into_owned(),
        mime == "text/html",
    ))
}
fn fetch(url: Url, start: Instant) -> Result<(String, bool)> {
    let host = url.host_str().ok_or("Missing host")?;
    let records = (host, 443)
        .to_socket_addrs()
        .map_err(|_| "DNS lookup failed.")?
        .filter(|a| a.is_ipv4());
    let addr = pin(records)?;
    let remaining = TIMEOUT
        .checked_sub(start.elapsed())
        .ok_or("Lookup timed out.")?;
    request(url, addr, remaining)
}
fn pin(mut records: impl Iterator<Item = std::net::SocketAddr>) -> Result<std::net::SocketAddr> {
    let addr = records.next().ok_or("No IPv4 address.")?;
    if !std::iter::once(addr)
        .chain(records)
        .all(|a| matches!(a.ip(),std::net::IpAddr::V4(ip) if public(ip)))
    {
        return Err("Destination refused.".into());
    }
    Ok(addr)
}
fn request(url: Url, addr: std::net::SocketAddr, remaining: Duration) -> Result<(String, bool)> {
    let host = url.host_str().ok_or("Missing host")?;
    let client = Client::builder()
        .https_only(true)
        .no_proxy()
        .http1_only()
        .redirect(reqwest::redirect::Policy::none())
        .resolve(host, addr)
        .timeout(remaining)
        .connect_timeout(remaining.min(Duration::from_secs(4)))
        .build()
        .map_err(|_| "HTTPS unavailable.")?;
    let response = client
        .get(url)
        .header(ACCEPT, "text/html, text/plain")
        .header(ACCEPT_ENCODING, "identity")
        .send()
        .map_err(|_| "HTTPS request failed.")?;
    page(
        response.status().as_u16(),
        &response.headers().clone(),
        response,
    )
}
pub fn research(text: &str, input: &mut (impl BufRead + IsTerminal)) -> Result<String> {
    if std::env::var("ASK_WEB").as_deref() != Ok("1") {
        return Err("Web disabled. Start chat with ASK_WEB=1 to opt in.".into());
    }
    let (raw, question) = text
        .split_once(' ')
        .ok_or("Use /web https://example.org QUESTION")?;
    let url = endpoint(raw)?;
    if question.trim().is_empty() {
        return Err("Provide a question.".into());
    }
    if !input.is_terminal() || !std::io::stderr().is_terminal() {
        return Err("Web requires interactive consent.".into());
    }
    eprint!("Fetch {url} directly? The URL goes to the host. Your question stays local. [y/N] ");
    let mut reply = String::new();
    input.read_line(&mut reply).map_err(|e| e.to_string())?;
    if reply.trim() != "y" {
        return Ok("Cancelled.".into());
    }
    // A stalled system resolver cannot be cancelled. Limit it to one pending lookup.
    static BUSY: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let start = Instant::now();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = match BUSY.try_lock() {
            Ok(_guard) => fetch(url, start),
            Err(_) => Err("Previous lookup still finishing.".into()),
        };
        let _ = tx.send(result);
    });
    let (body, html) = rx
        .recv_timeout(TIMEOUT)
        .map_err(|_| "Web lookup timed out.")??;
    let lines = extract::rank(&body, html, question);
    if lines.is_empty() {
        return Ok("No matching evidence found.".into());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    Ok(format!(
        "{raw} · Unix time {now} · source excerpts\n{}",
        lines.join("\n")
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn destinations() {
        for raw in [
            "https://127.0.0.1",
            "https://1.1.1.1",
            "http://example.org",
            "https://x:y@example.org/",
            "https://example.org:444",
            "https://example.org#x",
            "https://127.1",
            "https://2130706433",
            "https://[::1]",
            "https://a.b\\@x.y",
            "https://%31.example/",
        ] {
            assert!(endpoint(raw).is_err(), "{raw}")
        }
        assert!(endpoint("https://example.org:443/path?a=b").is_ok());
        for ip in [
            "127.0.0.1",
            "100.64.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "10.0.0.1",
            "172.31.0.1",
            "224.0.0.1",
            "198.18.0.1",
            "255.255.255.255",
        ] {
            assert!(!public(ip.parse().unwrap()))
        }
        assert!(public(Ipv4Addr::new(1, 1, 1, 1)));
    }
    #[test]
    fn mixed_addresses() {
        let records = ["1.1.1.1:443", "127.0.0.1:443"].map(|ip| ip.parse().unwrap());
        assert!(pin(records.into_iter()).is_err());
        assert!(pin(std::iter::empty()).is_err());
    }
    #[test]
    fn response_bounds() {
        let mut h = HeaderMap::new();
        assert!(page(200, &h, &b""[..]).is_err());
        h.insert(CONTENT_TYPE, "text/html; charset=utf-8".parse().unwrap());
        for status in [301, 404, 500] {
            assert!(page(status, &h, &b""[..]).is_err())
        }
        assert!(page(200, &h, std::io::repeat(65)).is_err());
        assert!(page(200, &h, &b"hello"[..]).is_ok());
        let mut dup = h.clone();
        dup.append(CONTENT_TYPE, "text/plain".parse().unwrap());
        assert!(page(200, &dup, &b"hello"[..]).is_err());
        h.insert(CONTENT_ENCODING, "gzip".parse().unwrap());
        assert!(page(200, &h, &b""[..]).is_err());
    }
}
