//! Static build info for Vmware Esxi 8 Pro.

pub const BUILD_VERSION: &str  = "v1.5.9";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "bc9127a06c96";
pub const BUILD_TIMESTAMP: u64 = 1783045449;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vmware Esxi 8 Pro", BUILD_VERSION, BUILD_CHANNEL)
}
