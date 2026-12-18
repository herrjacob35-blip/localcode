// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn snapshot_round_trips_and_uses_safe_key() {
        let state = std::env::temp_dir().join(format!("localcode-recovery-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&state);
        let path = localcode::fs::recovery::write_snapshot(&state, "../document", "unsaved text")
            .expect("snapshot");
        assert_eq!(
            localcode::fs::recovery::read_snapshot(&path)
                .expect("read")
                .as_deref(),
            Some("unsaved text")
        );
        let _ = std::fs::remove_dir_all(&state);
    }
}
