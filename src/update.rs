//! "A new version is out": asks github.com which release is the latest. No API and no extra
//! libraries: `curl` is asked where `/releases/latest` redirects to (`.../releases/tag/v0.4.0`),
//! which has no rate limit. The app only tells the user; downloading and installing stay manual.

/// Where "download" sends the user. Fixed on purpose: nothing from the network decides it.
pub const RELEASES_URL: &str = "https://github.com/ArthurGoesFurther/takecaredev-rs/releases/latest";

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

const NULL_DEVICE: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

/// The newest release's version (e.g. "0.4.0"), or `None` when offline or the answer looks odd.
pub fn latest() -> Option<String> {
    let out = crate::platform::quiet("curl")
        .args(["--silent", "--max-time", "10", "--proto", "=https", "--output", NULL_DEVICE, "--write-out", "%{redirect_url}", RELEASES_URL])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    parse_redirect(&String::from_utf8(out.stdout).ok()?)
}

/// "https://github.com/x/y/releases/tag/v0.4.0" → "0.4.0". Only digits and dots are accepted.
fn parse_redirect(url: &str) -> Option<String> {
    let (_, tag) = url.trim().split_once("/releases/tag/")?;
    let version = tag.strip_prefix('v').unwrap_or(tag);
    let ok = !version.is_empty() && version.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    ok.then(|| version.to_string())
}

fn parts(version: &str) -> Option<Vec<u64>> {
    version.split('.').map(|p| p.parse().ok()).collect()
}

/// Whether `latest` is a higher version than `current` (1.10.0 > 1.9.0; 0.4 == 0.4.0).
pub fn is_newer(latest: &str, current: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (parts(latest), parts(current)) else { return false };
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a > b
}

/// Developer helper: `takecaredev check-update`.
pub fn print_check() {
    let latest = latest();
    println!("current: {CURRENT}");
    println!("latest:  {}", latest.as_deref().unwrap_or("unknown (offline?)"));
    println!("update available: {}", latest.as_deref().is_some_and(|l| is_newer(l, CURRENT)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_from_the_redirect() {
        assert_eq!(parse_redirect("https://github.com/a/b/releases/tag/v0.4.0\n").as_deref(), Some("0.4.0"));
        assert_eq!(parse_redirect("https://github.com/a/b/releases/tag/0.5").as_deref(), Some("0.5"));
        assert_eq!(parse_redirect(""), None);
        assert_eq!(parse_redirect("https://github.com/a/b/releases"), None);
        // Whatever the network answers, only plain version numbers get through.
        assert_eq!(parse_redirect("https://github.com/a/b/releases/tag/v1.0; rm -rf ~"), None);
        assert_eq!(parse_redirect("https://github.com/a/b/releases/tag/v1..2"), None);
        assert_eq!(parse_redirect("https://github.com/a/b/releases/tag/nightly"), None);
    }

    #[test]
    fn compares_versions_as_numbers() {
        assert!(is_newer("0.4.1", "0.4.0"));
        assert!(is_newer("1.10.0", "1.9.0"));
        assert!(is_newer("0.4.0.1", "0.4.0"));
        assert!(!is_newer("0.4.0", "0.4.0"));
        assert!(!is_newer("0.4", "0.4.0"));
        assert!(!is_newer("0.3.2", "0.4.0"));
        assert!(!is_newer("garbage", "0.4.0"));
    }
}
