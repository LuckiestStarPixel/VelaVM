//! Reaching GitHub when the network can't: some networks reset connections to `raw.githubusercontent.com` (and
//! sometimes to `github.com` itself) while a GitHub mirror keeps working. Every URL that lives on GitHub is tried
//! directly first, then through the mirror prefix the user sets in `PRISMOCEAN_MIRROR`. There is no default mirror.
//!
//! The mirror takes the whole URL after the prefix, e.g. `https://<mirror>/github/https://github.com/…`.

use std::sync::OnceLock;

/// Hosts whose files the mirror can fetch.
const GITHUB_HOSTS: &[&str] =
    &["github.com", "raw.githubusercontent.com", "codeload.github.com", "objects.githubusercontent.com"];

/// The mirror prefix in force: `PRISMOCEAN_MIRROR` when set and not empty, otherwise none.
pub fn prefix() -> Option<&'static str> {
    static PREFIX: OnceLock<Option<String>> = OnceLock::new();
    PREFIX
        .get_or_init(|| {
            let value = std::env::var("PRISMOCEAN_MIRROR").ok()?;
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

/// Whether `url` lives on GitHub.
pub fn is_github(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
    let host = rest.split(['/', ':']).next().unwrap_or(rest);
    GITHUB_HOSTS.iter().any(|h| host.eq_ignore_ascii_case(h))
}

/// The URL through the mirror, when there is one and `url` is on GitHub.
pub fn mirrored(url: &str) -> Option<String> {
    let prefix = prefix()?;
    is_github(url).then(|| format!("{prefix}{url}"))
}

/// `url` followed by its mirror form under `prefix`: what to try, in order.
pub fn with_prefix(prefix: Option<&str>, url: &str) -> Vec<String> {
    match prefix {
        Some(prefix) if is_github(url) => vec![url.to_string(), format!("{prefix}{url}")],
        _ => vec![url.to_string()],
    }
}

/// `url` followed by its mirror form: what to try, in order.
pub fn expand(url: &str) -> Vec<String> {
    with_prefix(prefix(), url)
}

/// Whether `url` is served by the Internet Archive (`archive.org`, `iaXXXXX.us.archive.org`, `web.archive.org`).
pub fn is_archive(url: &str) -> bool {
    let host = host(url);
    host.eq_ignore_ascii_case("archive.org")
        || host.ends_with(".archive.org")
        || host.eq_ignore_ascii_case("archive.org.")
}

/// The Internet Archive through `PRISMOCEAN_ARCHIVE_MIRROR`, when that is set (the archive is unreachable from some
/// networks; the store's IPA files and the fallback IPSW copies live there, so a proxy in front is the only way in).
pub fn archive_mirrored(url: &str) -> Option<String> {
    static PREFIX: OnceLock<Option<String>> = OnceLock::new();
    let prefix = PREFIX
        .get_or_init(|| {
            let value = std::env::var("PRISMOCEAN_ARCHIVE_MIRROR").ok()?;
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(if trimmed.ends_with('/') { trimmed.to_string() } else { format!("{trimmed}/") })
        })
        .as_deref()?;
    is_archive(url).then(|| format!("{prefix}{url}"))
}

/// Every attempt for `url`, in order: the real host, the GitHub mirror, then the archive proxy.
pub fn expand_any(url: &str) -> Vec<String> {
    let mut urls = expand(url);
    if let Some(mirror) = archive_mirrored(url) {
        urls.push(mirror);
    }
    urls
}

/// The host named in `url`, for messages.
pub fn host(url: &str) -> &str {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
    let mut end = rest.len();
    for (i, c) in rest.char_indices() {
        if c == '/' {
            end = i;
            break;
        }
    }
    &rest[..end]
}

/// What a failed mirror attempt says in a message: the real host, not the gateway.
pub fn describe(url: &str) -> String {
    // A mirrored URL carries the real address after the prefix, so report that host instead of the gateway's.
    let mut schemes = url.match_indices("://").map(|(index, _)| index);
    schemes.next();
    let Some(second) = schemes.next() else {
        return host(url).to_string();
    };
    let begin = url[..second]
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
        .map_or(0, |index| index + 1);
    host(&url[begin..]).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIRROR: &str = "https://mirror.example/github/";

    #[test]
    fn github_urls_gain_a_mirror() {
        let direct = "https://raw.githubusercontent.com/LukeZGD/Legacy-iOS-Kit/abc/resources/jailbreak/freeze.tar.gz";
        let urls = with_prefix(Some(MIRROR), direct);
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0], direct);
        assert!(urls[1].starts_with(MIRROR));
        assert!(urls[1].ends_with(direct));
    }

    #[test]
    fn other_hosts_do_not() {
        assert_eq!(with_prefix(Some(MIRROR), "https://api.ipsw.me/v4/device/iPhone3,1").len(), 1);
        assert_eq!(with_prefix(None, "https://github.com/a/b/releases/download/v1/f").len(), 1);
        assert!(!is_github("https://example.com/x"));
        assert!(is_github("https://github.com/a/b/releases/download/v1/f"));
    }

    #[test]
    fn the_message_names_the_real_host() {
        let mirrored = format!("{MIRROR}https://github.com/a/b/releases/download/v1/f");
        assert_eq!(describe(&mirrored), "github.com");
        assert_eq!(describe("https://archive.org/download/x"), "archive.org");
    }
}
