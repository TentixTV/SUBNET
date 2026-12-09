//! SUBNET version scheme.
//!
//! Internally (Cargo, Tauri, updater) versions are SemVer, e.g. `0.0.1`.
//! Users see the SUBNET display form with a three-digit build part,
//! e.g. `v0.0.001`. `1.0.000` is reserved for the official release and is
//! set by hand only.

/// Formats a SemVer string (`MAJOR.MINOR.PATCH[-pre]`) as SUBNET display version.
pub fn display_version(semver: &str) -> String {
    let core = semver.split(['-', '+']).next().unwrap_or(semver);
    let mut parts = core.split('.');
    let major = parts.next().unwrap_or("0");
    let minor = parts.next().unwrap_or("0");
    let patch: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    format!("v{major}.{minor}.{patch:03}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_build_part_with_three_digits() {
        assert_eq!(display_version("0.0.1"), "v0.0.001");
        assert_eq!(display_version("0.1.42"), "v0.1.042");
        assert_eq!(display_version("0.0.1-alpha.3"), "v0.0.001");
    }
}
