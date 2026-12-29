//! Download only known model data. Never forward credentials or a signed URL to the UI.
use crate::packs::{Asset, check, verify};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    GitHub,
    ModelScope,
    HuggingFace,
}
impl Site {
    pub fn name(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::ModelScope => "ModelScope",
            Self::HuggingFace => "Hugging Face",
        }
    }
    fn allows(self, url: &Url) -> bool {
        if url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port().is_some()
        {
            return false;
        }
        let host = url.host_str().unwrap_or_default();
        match self {
            Self::GitHub => matches!(
                host,
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            ),
            Self::ModelScope => host == "modelscope.cn" || host.ends_with(".modelscope.cn"),
            Self::HuggingFace => {
                matches!(host, "huggingface.co" | "cdn-lfs.huggingface.co")
                    || host.ends_with(".hf.co")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub phase: &'static str,
    pub site: Option<Site>,
    pub percent: u8,
    pub rate: u64,
    pub bytes: Option<(crate::packs::Pack, u64, u64)>,
}
impl Status {
    pub fn local(phase: &'static str, percent: u8) -> Self {
        Self {
            phase,
            percent,
            site: None,
            rate: 0,
            bytes: None,
        }
    }
}

#[derive(Debug)]
enum Failure {
    Local(io::Error),
    Transient,
    Slow,
    Skip,
    Checksum,
}
impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Local(error)
    }
}

const SAMPLE_RANGE: &str = "bytes=0-65535";
pub(crate) fn sample(site: Site, url: &str, size: u64, stop: &AtomicBool) -> Option<Vec<u8>> {
    let res = request(site, url, Some(SAMPLE_RANGE), stop).ok()?;
    if res.status() != 206
        || res.header("Content-Range") != Some(format!("bytes 0-65535/{size}").as_str())
        || stop.load(std::sync::atomic::Ordering::Relaxed)
    {
        return None;
    }
    let mut data = vec![0; 65536];
    res.into_reader().read_exact(&mut data).ok()?;
    Some(data)
}

fn request(
    site: Site,
    address: &str,
    range: Option<&str>,
    stop: &AtomicBool,
) -> Result<ureq::Response, Failure> {
    let mut url = Url::parse(address).map_err(|_| Failure::Skip)?;
    for _ in 0..6 {
        check(stop)?;
        if !site.allows(&url) {
            return Err(Failure::Skip);
        }
        // Each CDN hop gets its own proxy decision, including bypass rules.
        let mut builder = ureq::AgentBuilder::new()
            .https_only(true)
            .try_proxy_from_env(false)
            .redirects(0)
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(15))
            .timeout_write(Duration::from_secs(10));
        if let Some(proxy) = crate::proxy::for_url(url.as_str())
            .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?
        {
            builder = builder.proxy(proxy);
        }
        let mut req = builder
            .build()
            .get(url.as_str())
            .set("Accept-Encoding", "identity")
            .set(
                "User-Agent",
                concat!("Snapling-Voiceover/", env!("CARGO_PKG_VERSION")),
            );
        check(stop)?;
        if range == Some(SAMPLE_RANGE) {
            req = req.timeout(Duration::from_secs(4));
        }
        if let Some(value) = range {
            req = req.set("Range", value);
        }
        let response = match req.call() {
            Ok(r) | Err(ureq::Error::Status(_, r)) => r,
            Err(_) => return Err(Failure::Transient),
        };
        match response.status() {
            200 | 206 => return Ok(response),
            301 | 302 | 303 | 307 | 308 => {
                url = url
                    .join(response.header("Location").ok_or(Failure::Skip)?)
                    .map_err(|_| Failure::Skip)?;
            }
            407 => return Err(io::Error::from(io::ErrorKind::InvalidInput).into()),
            // Leave a throttled origin alone for this transfer, even if it supplied a long Retry-After.
            408 | 500 | 502 | 503 | 504 if response.header("Retry-After").is_none() => {
                return Err(Failure::Transient);
            }
            _ => return Err(Failure::Skip),
        }
    }
    Err(Failure::Skip)
}

pub fn saved(path: &Path) -> io::Result<u64> {
    match path.symlink_metadata() {
        Ok(m) if m.is_file() => Ok(m.len()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Ok(_) => Err(io::ErrorKind::InvalidData.into()),
        Err(e) => Err(e),
    }
}

fn stream(
    res: ureq::Response,
    path: &Path,
    (start, size): (u64, u64),
    stop: &AtomicBool,
    switch_if_slow: bool,
    mut progress: impl FnMut(u64, u64),
) -> Result<(), Failure> {
    let offset = match res.status() {
        // ModelScope can return 200 with exact partial content on non-LFS files.
        200 | 206
            if res.header("Content-Range")
                == Some(format!("bytes {start}-{}/{size}", size - 1).as_str()) =>
        {
            start
        }
        200 if res.header("Content-Range").is_none() => 0,
        _ => return Err(Failure::Skip),
    };
    if res
        .header("Content-Length")
        .is_some_and(|s| s.parse::<u64>() != Ok(size - offset))
        || res
            .header("Content-Encoding")
            .is_some_and(|v| !v.eq_ignore_ascii_case("identity"))
    {
        return Err(Failure::Skip);
    }
    check(stop)?;
    let mut file = if start == 0 {
        if path.try_exists()? {
            fs::remove_file(path)?;
        }
        File::create_new(path)?
    } else {
        let f = File::options().append(true).open(path)?;
        if f.metadata()?.len() != start {
            return Err(io::Error::from(io::ErrorKind::InvalidData).into());
        }
        f
    };
    let mut reader = res.into_reader();
    let mut buf = [0; 65536];
    let mut pos = offset;
    let mut sample = (Instant::now(), pos);
    let mut slow = sample;
    while pos < size {
        check(stop)?;
        let count = reader.read(&mut buf).map_err(|_| Failure::Transient)?;
        if count == 0 {
            return Err(Failure::Transient);
        }
        let next = pos + count as u64;
        if next > size {
            return Err(Failure::Skip);
        }
        // A server ignoring Range may send 200. Keep the existing partial if that stream breaks too.
        if next > start {
            file.write_all(&buf[start.saturating_sub(pos) as usize..count])?;
        }
        pos = next;
        let elapsed = sample.0.elapsed();
        if elapsed >= Duration::from_millis(500) || pos == size {
            let rate = ((pos - sample.1) as f64 / elapsed.as_secs_f64().max(0.001)) as u64;
            progress(pos.max(start), rate);
            sample = (Instant::now(), pos);
        }
        if switch_if_slow && slow.0.elapsed() >= Duration::from_secs(20) {
            if pos - slow.1 < 20 * 48 * 1024 && size - pos > 4_000_000 {
                return Err(Failure::Slow);
            }
            slow = sample;
        }
    }
    file.flush()?;
    Ok(())
}

fn backoff(stop: &AtomicBool, attempt: usize) -> io::Result<()> {
    for _ in 0..(10 << attempt) {
        check(stop)?;
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

pub type Origin = (Site, String);

pub fn receive(
    asset: Asset,
    path: &Path,
    sources: &[Origin],
    allow_other_layout: bool,
    stop: &AtomicBool,
    progress: impl FnMut(&'static str, Site, u64, u64),
) -> io::Result<File> {
    transfer(
        asset,
        path,
        (sources, allow_other_layout),
        stop,
        progress,
        |(site, url), n| {
            let range = (n > 0).then(|| format!("bytes={n}-"));
            request(*site, url, range.as_deref(), stop)
        },
        backoff,
    )
}

fn transfer(
    asset: Asset,
    path: &Path,
    (sources, allow_other_layout): (&[Origin], bool),
    stop: &AtomicBool,
    mut progress: impl FnMut(&'static str, Site, u64, u64),
    mut fetch: impl FnMut(&Origin, u64) -> Result<ureq::Response, Failure>,
    wait: impl Fn(&AtomicBool, usize) -> io::Result<()>,
) -> io::Result<File> {
    let mut remaining: std::collections::VecDeque<_> = sources.iter().collect();
    let mut bad_hash = false;
    let mut length = saved(path)?;
    check(stop)?;
    if length >= asset.1 {
        match verify(path, asset) {
            Ok(file) => return Ok(file),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => fs::remove_file(path)?,
            Err(e) => return Err(e),
        }
        length = 0;
    }
    for attempt in 0..4 {
        let Some(origin) = remaining.pop_front() else {
            break;
        };
        let site = origin.0;
        if attempt > 0 {
            progress("retry", site, length, 0);
            wait(stop, attempt - 1)?;
        }
        check(stop)?;
        progress(
            if length > 0 { "resuming" } else { "connecting" },
            site,
            length,
            0,
        );
        let result = fetch(origin, length)
            .and_then(|response| {
                stream(
                    response,
                    path,
                    (length, asset.1),
                    stop,
                    attempt == 0 && (!remaining.is_empty() || allow_other_layout),
                    |n, rate| progress("downloading", site, n, rate),
                )
            })
            .and_then(|()| {
                check(stop)?;
                progress("verifying", site, asset.1, 0);
                match verify(path, asset) {
                    Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                        fs::remove_file(path)?;
                        Err(Failure::Checksum)
                    }
                    file => file.map_err(Failure::Local),
                }
            });
        match result {
            Ok(file) => return Ok(file),
            Err(Failure::Local(e)) => return Err(e),
            Err(Failure::Slow) if remaining.is_empty() && allow_other_layout => break,
            Err(Failure::Slow | Failure::Transient) => remaining.push_back(origin),
            Err(Failure::Checksum) => {
                // A stale prefix may be the culprit. Allow one clean restart.
                if !bad_hash && length > 0 {
                    remaining.push_back(origin);
                }
                bad_hash = true;
            }
            Err(Failure::Skip) => {}
        }
        length = saved(path)?;
    }
    Err(if bad_hash {
        io::ErrorKind::InvalidData
    } else {
        io::ErrorKind::NotConnected
    }
    .into())
}

#[cfg(test)]
#[path = "download_tests.rs"]
mod tests;
