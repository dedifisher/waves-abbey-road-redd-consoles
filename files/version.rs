//! Static build info for Waves Abbey Road Redd Consoles.

pub const BUILD_VERSION: &str  = "v4.9.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "bbefbba0a945";
pub const BUILD_TIMESTAMP: u64 = 1731541363;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Abbey Road Redd Consoles", BUILD_VERSION, BUILD_CHANNEL)
}
