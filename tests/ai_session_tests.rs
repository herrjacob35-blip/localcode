// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn context_preview_delimits_untrusted_content() {
        let context = localcode::ai::context::AiContext {
            file_name: Some("main.rs".to_owned()),
            selection: Some("fn main() {}".to_owned()),
            snippets: Vec::new(),
        };
        let preview = context.preview(4096);
        assert!(preview.contains("<localcode-untrusted-file-content>"));
        assert!(preview.contains("fn main() {}"));
        assert!(preview.contains("</localcode-untrusted-file-content>"));
    }

    #[test]
    fn session_history_is_bounded_and_deleteable() {
        let mut session = localcode::ai::AiSession::default();
        session.push(localcode::ai::ChatRole::User, "hello");
        session.push(localcode::ai::ChatRole::Assistant, "hi");
        assert_eq!(session.messages.len(), 2);
        let directory = std::env::temp_dir().join(format!("localcode-ai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        session.save(&directory).expect("save");
        assert!(directory.join("ai-history.json").is_file());
        localcode::ai::AiSession::delete_all(&directory).expect("delete");
        assert!(!directory.join("ai-history.json").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn ollama_lists_models_against_a_loopback_server() {
        use localcode::ai::backend::LocalBackend;
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
        let port = listener.local_addr().expect("address").port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut request = [0; 4096];
            let count = stream.read(&mut request).expect("read");
            assert!(String::from_utf8_lossy(&request[..count]).contains("/api/tags"));
            let body = r#"{"models":[{"name":"local-model","model":"local-model"}]}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("write");
        });
        let mut backend = localcode::ai::ollama::Ollama::new("127.0.0.1", port).expect("backend");
        let models = backend.list_models().expect("models");
        server.join().expect("server");
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].id, "local-model");
    }
}
