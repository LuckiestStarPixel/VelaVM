//! GitHub can be unreachable on some networks (connections reset), while a mirror still serves the same files. The
//! firmwarekit only ever fetches the jailbreak kit from `raw.githubusercontent.com`, so this is all it needs:
//! `TOUCHBOX_MIRROR` (empty disables it) or the EdgeOne gateway, which takes the whole URL after its prefix.

use std::sync::OnceLock;

/// The default gateway: it fronts `github.com` and `raw.githubusercontent.com` in one prefix.
pub const DEFAULT_MIRROR: &str = "https://eo.gh-proxy.cn/github/";

/// The mirror prefix in force, if any.
pub fn prefix() -> Option<&'static str> {
    static PREFIX: OnceLock<Option<String>> = OnceLock::new();
    PREFIX
        .get_or_init(|| {
            let value = match std::env::var("TOUCHBOX_MIRROR") {
                Ok(value) => value,
                Err(_) => DEFAULT_MIRROR.to_string(),
            };
            let trimmed = value.trim();
            if trimmed.is_empty() {
                None
            } else if trimmed.ends_with('/') {
                Some(trimmed.to_string())
            } else {
                Some(format!("{trimmed}/"))
            }
        })
        .as_deref()
}

/// Whether `url` is a GitHub URL the mirror can fetch.
pub fn is_github(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
    let host = rest.split(['/', ':']).next().unwrap_or(rest);
    ["github.com", "raw.githubusercontent.com", "codeload.github.com", "objects.githubusercontent.com"]
        .iter()
        .any(|h| host.eq_ignore_ascii_case(h))
}

/// `url` first, then the same file through the mirror.
pub fn expand(url: &str) -> Vec<String> {
    match prefix() {
        Some(prefix) if is_github(url) => vec![url.to_string(), format!("{prefix}{url}")],
        _ => vec![url.to_string()],
    }
}
