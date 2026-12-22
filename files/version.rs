//! Static build info for Xfer Serum 3.

pub const BUILD_VERSION: &str  = "v4.1.2";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "a7ddf2a25ca5";
pub const BUILD_TIMESTAMP: u64 = 1708262559;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Xfer Serum 3", BUILD_VERSION, BUILD_CHANNEL)
}
