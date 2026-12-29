//! Resolve the proxy for each HTTPS hop, including redirects. Never log a proxy
//! URL (it may contain credentials) or give signed asset URLs to discovery.
use std::{
    env,
    net::IpAddr,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::Duration,
};
use url::Url;

type Route = Result<Option<ureq::Proxy>, &'static str>;
const ERROR: &str = "proxy";

pub(crate) fn for_url(url: &str) -> Route {
    resolve(
        url,
        |key| match env::var(key) {
            Ok(value) => Ok(Some(value)),
            Err(env::VarError::NotPresent) => Ok(None),
            Err(_) => Err(ERROR),
        },
        desktop,
    )
}

fn resolve(
    url: &str,
    read: impl Fn(&str) -> Result<Option<String>, &'static str>,
    fallback: impl FnOnce(Url) -> Route,
) -> Route {
    let mut origin = Url::parse(url).map_err(|_| ERROR)?;
    if origin.scheme() != "https" || !origin.username().is_empty() || origin.password().is_some() {
        return Err(ERROR);
    }
    origin.set_query(None);
    origin.set_fragment(None);
    origin.set_path("/");
    for key in ["no_proxy", "NO_PROXY"] {
        if let Some(value) = read(key)?.filter(|v| !v.trim().is_empty()) {
            if bypass(&origin, &value, true) {
                return Ok(None);
            }
            break;
        }
    }
    // HTTP_PROXY applies to plaintext HTTP destinations only.
    for key in ["https_proxy", "HTTPS_PROXY", "all_proxy", "ALL_PROXY"] {
        if let Some(value) = read(key)?.filter(|v| !v.trim().is_empty()) {
            return endpoint(&value);
        }
    }
    fallback(origin)
}

fn endpoint(value: &str) -> Route {
    let value = value.trim();
    let proxy = if value.contains("://") {
        Url::parse(value)
    } else {
        Url::parse(&format!("http://{value}"))
    }
    .map_err(|_| ERROR)?;
    // ureq 2 supports HTTP CONNECT. Do not silently reinterpret a TLS or SOCKS
    // proxy, or pass IPv6 to its host:port parser (which splits on ':').
    // The client also sends escaped credentials literally. Reject these
    // rather than sending an incorrect password to the proxy.
    if proxy.scheme() != "http"
        || proxy.host_str().is_none_or(|host| host.contains(':'))
        || proxy.username().contains('%')
        || proxy
            .password()
            .is_some_and(|password| password.contains('%'))
        || proxy.port() == Some(0)
        || proxy.path() != "/"
        || proxy.query().is_some()
        || proxy.fragment().is_some()
        || value.contains(['\\', '\r', '\n'])
    {
        return Err(ERROR);
    }
    ureq::Proxy::new(proxy.as_str())
        .map(Some)
        .map_err(|_| ERROR)
}

fn bypass(url: &Url, entries: &str, domain_suffix: bool) -> bool {
    let host = url
        .host_str()
        .unwrap_or_default()
        .trim_matches(['[', ']'])
        .trim_end_matches('.');
    entries.split([',', ';', ' ']).any(|entry| {
        let entry = entry.trim().to_ascii_lowercase();
        let mut rule = entry.as_str();
        if let Some((name, port)) = rule.rsplit_once(':')
            && (!name.contains(':') || name.ends_with(']'))
        {
            if port.parse::<u16>().ok() != url.port_or_known_default() {
                return false;
            }
            rule = name;
        }
        let rule = rule.trim_matches(['[', ']']).trim_end_matches('.');
        if rule == "*" || rule == host || (rule == "<local>" && !host.contains(['.', ':'])) {
            return true;
        }
        if let Some((network, bits)) = rule.split_once('/') {
            return match (host.parse(), network.parse(), bits.parse::<u32>()) {
                (Ok(IpAddr::V4(a)), Ok(IpAddr::V4(b)), Ok(n @ 0..=32)) => {
                    (u32::from(a) ^ u32::from(b)).leading_zeros() >= n
                }
                (Ok(IpAddr::V6(a)), Ok(IpAddr::V6(b)), Ok(n @ 0..=128)) => {
                    (u128::from(a) ^ u128::from(b)).leading_zeros() >= n
                }
                _ => false,
            };
        }
        if let Some((prefix, suffix)) = rule.split_once('*') {
            return host
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.ends_with(suffix));
        }
        let suffix = rule.trim_start_matches('.');
        domain_suffix
            && !suffix.is_empty()
            && host.parse::<IpAddr>().is_err()
            && (host == suffix || host.strip_suffix(suffix).is_some_and(|s| s.ends_with('.')))
    })
}

// Native auto-discovery can block in a PAC script, resolver or system service.
// Bound both the wait and the number of workers if a service is unresponsive.
fn desktop(origin: Url) -> Route {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    struct Slot;
    impl Drop for Slot {
        fn drop(&mut self) {
            ACTIVE.fetch_sub(1, Ordering::Relaxed);
        }
    }
    let active = ACTIVE.fetch_add(1, Ordering::Relaxed);
    let slot = Slot;
    if active >= 4 {
        // Dropping this slot releases the reservation on every early return.
        return Err(ERROR);
    }
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .spawn(move || {
            let _slot = slot;
            let _ = tx.send(system::lookup(&origin));
        })
        .map_err(|_| ERROR)?;
    rx.recv_timeout(Duration::from_secs(6)).map_err(|_| ERROR)?
}

#[cfg(any(windows, test))]
fn windows_route(origin: &Url, servers: &str, exceptions: &str) -> Route {
    if bypass(origin, exceptions, false) || servers.trim().is_empty() {
        return Ok(None);
    }
    let mut generic = None;
    let mut socks = false;
    for server in servers
        .split([';', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match server
            .split_once('=')
            .filter(|(scheme, _)| scheme.chars().all(|c| c.is_ascii_alphabetic()))
        {
            Some((scheme, v)) if scheme.eq_ignore_ascii_case("https") => return endpoint(v),
            Some((scheme, _)) if scheme.eq_ignore_ascii_case("socks") => socks = true,
            None if generic.is_none() => generic = Some(server),
            _ => {}
        }
    }
    match generic {
        Some(value) => endpoint(value),
        None if socks => Err(ERROR),
        None => Ok(None), // Explicit per-protocol settings with no HTTPS entry.
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::{ffi::c_void, ptr::null};
    use windows_sys::Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, GetLastError, GlobalFree},
        Networking::WinHttp::*,
    };

    // WinHTTP returns null or a NUL-terminated string allocated with GlobalAlloc.
    unsafe fn take(value: *mut u16) -> Result<String, &'static str> {
        if value.is_null() {
            return Ok(String::new());
        }
        unsafe {
            let mut len = 0;
            while *value.add(len) != 0 {
                len += 1;
            }
            let text = String::from_utf16(std::slice::from_raw_parts(value, len));
            GlobalFree(value.cast());
            text.map_err(|_| ERROR)
        }
    }

    pub(super) fn lookup(origin: &Url) -> Route {
        let mut config = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default();
        // SAFETY: Only initialized output pointers are used. The PAC string
        // remains allocated until the synchronous call has finished.
        unsafe {
            if WinHttpGetIEProxyConfigForCurrentUser(&mut config) == 0 {
                // A new Windows user profile can have no Internet Settings yet.
                return if GetLastError() == ERROR_FILE_NOT_FOUND {
                    Ok(None)
                } else {
                    Err(ERROR)
                };
            }
            let servers = take(config.lpszProxy);
            let exceptions = take(config.lpszProxyBypass);
            let pac = config.lpszAutoConfigUrl;
            if !pac.is_null() {
                let result = automatic(origin, pac);
                GlobalFree(pac.cast());
                return result;
            }
            let servers = servers?;
            if servers.trim().is_empty() && config.fAutoDetect != 0 {
                return automatic(origin, null());
            }
            windows_route(origin, &servers, &exceptions?)
        }
    }

    unsafe fn automatic(origin: &Url, pac: *const u16) -> Route {
        let mut options = WINHTTP_AUTOPROXY_OPTIONS::default();
        if pac.is_null() {
            options.dwFlags = WINHTTP_AUTOPROXY_AUTO_DETECT;
            options.dwAutoDetectFlags =
                WINHTTP_AUTO_DETECT_TYPE_DHCP | WINHTTP_AUTO_DETECT_TYPE_DNS_A;
        } else {
            options.dwFlags = WINHTTP_AUTOPROXY_CONFIG_URL;
            options.lpszAutoConfigUrl = pac;
        }
        // Keep fAutoLogonIfChallenged disabled. Never send Windows credentials.
        let url: Vec<_> = origin.as_str().encode_utf16().chain([0]).collect();
        let mut info = WINHTTP_PROXY_INFO::default();
        unsafe {
            let session: *mut c_void =
                WinHttpOpen(null(), WINHTTP_ACCESS_TYPE_NO_PROXY, null(), null(), 0);
            if session.is_null() {
                return Err(ERROR);
            }
            WinHttpSetTimeouts(session, 2000, 2000, 2000, 2000);
            let ok = WinHttpGetProxyForUrl(session, url.as_ptr(), &mut options, &mut info);
            let last = GetLastError();
            WinHttpCloseHandle(session);
            if ok == 0 {
                // WPAD is on by default on many networks without a PAC.
                return if pac.is_null() && last == ERROR_WINHTTP_AUTODETECTION_FAILED {
                    Ok(None)
                } else {
                    Err(ERROR)
                };
            }
            let servers = take(info.lpszProxy);
            let exceptions = take(info.lpszProxyBypass);
            let servers = servers?;
            match info.dwAccessType {
                WINHTTP_ACCESS_TYPE_NO_PROXY => Ok(None),
                WINHTTP_ACCESS_TYPE_NAMED_PROXY if !servers.trim().is_empty() => {
                    windows_route(origin, &servers, &exceptions?)
                }
                _ => Err(ERROR),
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use libloading::{Library, Symbol};
    use std::{
        ffi::{CStr, CString, c_char, c_void},
        ptr::null_mut,
        sync::OnceLock,
    };

    type DefaultResolver = unsafe extern "C" fn() -> *mut c_void;
    type Lookup = unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        *mut c_void,
        *mut *mut c_void,
    ) -> *mut *mut c_char;
    type Free = unsafe extern "C" fn(*mut *mut c_char);

    pub(super) fn lookup(origin: &Url) -> Route {
        // GIO uses the installed desktop resolver, e.g. glib-networking or
        // libproxy. Minimal environments without GIO still support env proxies.
        static GIO: OnceLock<Option<Library>> = OnceLock::new();
        let Some(lib) = GIO.get_or_init(|| unsafe { Library::new("libgio-2.0.so.0").ok() }) else {
            return Ok(None);
        };
        let url = CString::new(origin.as_str()).map_err(|_| ERROR)?;
        // SAFETY: stable GIO ABI. The default resolver is borrowed. The returned
        // string vector is owned and freed once, including on conversion errors.
        unsafe {
            let default: Symbol<'_, DefaultResolver> = lib
                .get(b"g_proxy_resolver_get_default")
                .map_err(|_| ERROR)?;
            let resolve: Symbol<'_, Lookup> =
                lib.get(b"g_proxy_resolver_lookup").map_err(|_| ERROR)?;
            let free: Symbol<'_, Free> = lib.get(b"g_strfreev").map_err(|_| ERROR)?;
            let resolver = default();
            if resolver.is_null() {
                return Err(ERROR);
            }
            let list = resolve(resolver, url.as_ptr(), null_mut(), null_mut());
            if list.is_null() {
                return Err(ERROR);
            }
            let result = if (*list).is_null() {
                Err(ERROR)
            } else {
                match CStr::from_ptr(*list).to_str() {
                    Ok("direct://") => Ok(None),
                    Ok(value) => endpoint(value),
                    Err(_) => Err(ERROR),
                }
            };
            free(list);
            result
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use core_foundation::{
        array::{CFArray, CFArrayRef},
        base::{CFType, TCFType},
        dictionary::{CFDictionary, CFDictionaryRef},
        number::CFNumber,
        string::{CFString, CFStringRef},
        url::{CFURL, CFURLCreateWithString, CFURLRef},
    };
    use std::ptr::null;

    #[link(name = "CFNetwork", kind = "framework")]
    unsafe extern "C" {
        fn CFNetworkCopySystemProxySettings() -> CFDictionaryRef;
        fn CFNetworkCopyProxiesForURL(url: CFURLRef, settings: CFDictionaryRef) -> CFArrayRef;
        static kCFProxyTypeKey: CFStringRef;
        static kCFProxyTypeNone: CFStringRef;
        static kCFProxyTypeHTTP: CFStringRef;
        static kCFProxyTypeHTTPS: CFStringRef;
        static kCFProxyHostNameKey: CFStringRef;
        static kCFProxyPortNumberKey: CFStringRef;
    }

    pub(super) fn lookup(origin: &Url) -> Route {
        let text = CFString::new(origin.as_str());
        // SAFETY: CFNetwork returns an ordered array of proxy dictionaries,
        // respecting the system exceptions. Create/Copy results are owned.
        unsafe {
            let raw = CFURLCreateWithString(null(), text.as_concrete_TypeRef(), null());
            if raw.is_null() {
                return Err(ERROR);
            }
            let url = CFURL::wrap_under_create_rule(raw);
            let raw = CFNetworkCopySystemProxySettings();
            if raw.is_null() {
                return Err(ERROR);
            }
            let settings: CFDictionary = CFDictionary::wrap_under_create_rule(raw);
            let raw = CFNetworkCopyProxiesForURL(
                url.as_concrete_TypeRef(),
                settings.as_concrete_TypeRef(),
            );
            if raw.is_null() {
                return Err(ERROR);
            }
            let list: CFArray<CFDictionary<CFType, CFType>> = CFArray::wrap_under_create_rule(raw);
            let item = list.get(0).ok_or(ERROR)?;
            let field = |key: CFStringRef| item.find(key.cast::<std::ffi::c_void>()).ok_or(ERROR);
            let kind = field(kCFProxyTypeKey)?
                .downcast::<CFString>()
                .ok_or(ERROR)?;
            if kind == CFString::wrap_under_get_rule(kCFProxyTypeNone) {
                return Ok(None);
            }
            if kind != CFString::wrap_under_get_rule(kCFProxyTypeHTTP)
                && kind != CFString::wrap_under_get_rule(kCFProxyTypeHTTPS)
            {
                // Do not bypass a required PAC script or unsupported proxy.
                return Err(ERROR);
            }
            let host = field(kCFProxyHostNameKey)?
                .downcast::<CFString>()
                .ok_or(ERROR)?;
            let port = field(kCFProxyPortNumberKey)?
                .downcast::<CFNumber>()
                .and_then(|n| n.to_i32())
                .ok_or(ERROR)?;
            endpoint(&format!("{host}:{port}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_env(url: &str, vars: &[(&str, &str)]) -> Route {
        resolve(
            url,
            |key| {
                Ok(vars
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| v.to_string()))
            },
            |_| panic!("unexpected desktop lookup"),
        )
    }

    #[test]
    fn destination_specific_proxy_and_bypass_are_checked_per_hop() {
        let vars = [
            ("ALL_PROXY", "socks5://other:1234"),
            ("HTTPS_PROXY", "http://127.0.0.1:7890"),
            ("no_proxy", ".example.org:443,localhost"),
        ];
        assert!(
            with_env("https://cdn.example.org", &vars)
                .unwrap()
                .is_none()
        );
        for url in [
            "https://cdn.example.org:8443",
            "https://notexample.org",
            "https://mirror.test",
        ] {
            assert_eq!(with_env(url, &vars), endpoint("127.0.0.1:7890"));
        }
        assert!(
            with_env("https://mirror.test", &[("NO_PROXY", "*")])
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn only_the_https_origin_goes_to_the_system_resolver() {
        let result = resolve(
            "https://files.test:8443/archive?token=secret#hidden",
            |key| Ok((key == "HTTP_PROXY").then(|| "unused:80".into())),
            |origin| {
                assert_eq!(origin.as_str(), "https://files.test:8443/");
                Ok(None)
            },
        );
        assert_eq!(result, Ok(None));
        for url in ["http://files.test", "https://private:pwd@files.test"] {
            assert_eq!(with_env(url, &[]), Err(ERROR));
        }
    }

    #[test]
    fn unsupported_or_malformed_proxy_never_downgrades_to_direct() {
        for value in [
            "https://secret:pwd@proxy:8765",
            "http://secret:p%40ss@proxy:8765",
            "http://se%23cret:pwd@proxy:8765",
            "socks5://host:1080",
            "host:0",
            "host:oops",
            "host:70000",
            "http://host/path",
            "http://[::1]:8888",
        ] {
            assert_eq!(
                with_env("https://models.test", &[("all_proxy", value)]),
                Err(ERROR)
            );
        }
        assert!(
            endpoint("http://user:password@host:8888")
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn bypass_matches_ip_networks_without_dns() {
        let check = |url: &str, spec| bypass(&Url::parse(url).unwrap(), spec, true);
        assert!(check("https://10.12.12.9", "10.12.0.0/16"));
        assert!(!check("https://10.13.12.9", "10.12.0.0/16"));
        assert!(check("https://[2001:db8::8]", "2001:db8::/32"));
        assert!(check("https://[::1]", "[::1]:443"));
        assert!(!check("https://10.13.12.9", "12.9"));
    }

    #[test]
    fn windows_manual_proxy_respects_https_and_exceptions() {
        let servers = "http=local:81;https=proxy:8080;socks=other:1080";
        let check = |url: &str| {
            windows_route(
                &Url::parse(url).unwrap(),
                servers,
                "<local>;*.corp;10.*;files.test",
            )
        };
        for url in [
            "https://intranet",
            "https://assets.corp",
            "https://10.2.3.4",
            "https://files.test",
        ] {
            assert_eq!(check(url), Ok(None));
        }
        assert_eq!(check("https://sub.files.test"), endpoint("proxy:8080"));
        let origin = Url::parse("https://files.test").unwrap();
        assert_eq!(
            windows_route(&origin, "127.0.0.1:7890", ""),
            endpoint("127.0.0.1:7890")
        );
        assert_eq!(windows_route(&origin, "http=local:81", ""), Ok(None));
        assert_eq!(windows_route(&origin, "socks=other:1080", ""), Err(ERROR));
    }
}
