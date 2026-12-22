//! Static build info for Waves Cla Effects.

pub const BUILD_VERSION: &str  = "v1.1.19";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "84bfe5cbb855";
pub const BUILD_TIMESTAMP: u64 = 1751459341;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Cla Effects", BUILD_VERSION, BUILD_CHANNEL)
}
