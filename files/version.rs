//! Static build info for Immersity Ai Pro.

pub const BUILD_VERSION: &str  = "v4.8.7";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "a7a8251701fe";
pub const BUILD_TIMESTAMP: u64 = 1768067032;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Immersity Ai Pro", BUILD_VERSION, BUILD_CHANNEL)
}
