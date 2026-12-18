// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod atomic;
pub mod find_in_files;
pub mod glob;
pub mod ignore;
pub mod path_safe;
pub mod permissions;
pub mod project;
pub mod recent;
pub mod recovery;
pub mod walker;
pub mod watcher;

/// Public scaffold for the fs module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
