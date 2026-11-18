//! Static build info for U He Satin 2.

pub const BUILD_VERSION: &str  = "v3.4.26";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "8e7c565d27dc";
pub const BUILD_TIMESTAMP: u64 = 1763016765;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "U He Satin 2", BUILD_VERSION, BUILD_CHANNEL)
}
