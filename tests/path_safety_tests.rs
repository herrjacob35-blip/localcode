// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn traversal_is_rejected_or_normalized() {
        let root = std::env::temp_dir().join("localcode-project");
        assert!(localcode::fs::path_safe::inside(
            &root,
            &root.join("src/main.rs")
        ));
        assert!(!localcode::fs::path_safe::inside(
            &root,
            &root.join("../secret")
        ));
        assert_eq!(
            localcode::fs::path_safe::normalize(&root.join("src/../main.rs")),
            root.join("main.rs")
        );
    }
}
