// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn atomic_write_replaces_content_in_place() {
        let directory =
            std::env::temp_dir().join(format!("localcode-atomic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("directory");
        let path = directory.join("file.txt");
        localcode::fs::atomic::atomic_write(&path, b"before").expect("first write");
        localcode::fs::atomic::atomic_write(&path, b"after").expect("second write");
        assert_eq!(std::fs::read(&path).expect("read"), b"after");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn read_only_target_is_not_replaced() {
        let directory =
            std::env::temp_dir().join(format!("localcode-readonly-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("directory");
        let path = directory.join("file.txt");
        std::fs::write(&path, b"before").expect("write");
        let mut permissions = std::fs::metadata(&path).expect("metadata").permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&path, permissions).expect("readonly");
        assert!(localcode::fs::atomic::atomic_write(&path, b"after").is_err());
        let _ = std::fs::remove_dir_all(&directory);
    }
}
