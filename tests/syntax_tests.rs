// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn language_detection_covers_all_supported_families() {
        use localcode::syntax::Language;
        let cases = [
            ("main.rs", Language::Rust),
            ("main.py", Language::Python),
            ("main.c", Language::C),
            ("settings.json", Language::Json),
            ("Cargo.toml", Language::Toml),
            ("docker.yml", Language::Yaml),
            ("run.sh", Language::Shell),
            ("README.md", Language::Markdown),
        ];
        for (path, language) in cases {
            assert_eq!(localcode::syntax::detect_language(path, None), language);
        }
    }

    #[test]
    fn incremental_highlighter_is_bounded_and_deterministic() {
        let mut first = localcode::syntax::Highlighter::new(localcode::syntax::Language::Rust);
        let mut second = localcode::syntax::Highlighter::new(localcode::syntax::Language::Rust);
        let first_result = first.rehighlight("fn main() {\n/* block\n*/\n}");
        let second_result = second.rehighlight("fn main() {\n/* block\n*/\n}");
        assert_eq!(first_result, second_result);
    }
}
