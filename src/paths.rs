// SPDX-License-Identifier: Apache-2.0
//! Platform-aware locations for configuration, state, and cache data.

use std::env;
use std::path::PathBuf;

use crate::error::{Error, Result};

/// Resolved user data directories used by localcode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySet {
    /// Settings and user themes.
    pub config: PathBuf,
    /// Logs, crash reports, and recovery snapshots.
    pub state: PathBuf,
    /// Rebuildable data.
    pub cache: PathBuf,
}

impl DirectorySet {
    /// Resolves standard platform directories, honoring a config override.
    pub fn resolve(config_override: Option<PathBuf>) -> Result<Self> {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .ok_or_else(|| Error::new("could not determine the user home directory"))?;

        #[cfg(target_os = "windows")]
        let (default_config, state, cache) = {
            let app_data = env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("AppData/Roaming"));
            let local_data = env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("AppData/Local"));
            (
                app_data.join("localcode"),
                local_data.join("localcode/state"),
                local_data.join("localcode/cache"),
            )
        };

        #[cfg(not(target_os = "windows"))]
        let (default_config, state, cache) = {
            let config_home = env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config"));
            let data_home = env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/state"));
            let cache_home = env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".cache"));
            (
                config_home.join("localcode"),
                data_home.join("localcode"),
                cache_home.join("localcode"),
            )
        };

        Ok(Self {
            config: config_override.unwrap_or(default_config),
            state,
            cache,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DirectorySet;
    use std::path::PathBuf;

    #[test]
    fn honors_explicit_configuration_directory() {
        let directories = DirectorySet::resolve(Some(PathBuf::from("custom-config")))
            .expect("home directory should be available");
        assert_eq!(directories.config, PathBuf::from("custom-config"));
    }
}
