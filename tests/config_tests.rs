// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn parser_is_bounded_and_rejects_malformed_lines() {
        let values =
            localcode::config::parser::parse("# comment\nlsp_enabled=true\nai_enabled=false\n")
                .expect("config");
        assert_eq!(values.get("lsp_enabled").map(String::as_str), Some("true"));
        assert!(localcode::config::parser::parse("missing equals").is_err());
        let oversized = "x".repeat(localcode::config::parser::MAX_CONFIG_BYTES + 1);
        assert!(localcode::config::parser::parse(&oversized).is_err());
    }

    #[test]
    fn safe_mode_disables_optional_features() {
        let settings = localcode::config::settings::Settings::safe();
        assert!(settings.safe_mode);
        assert!(!settings.lsp_enabled);
        assert!(!settings.ai_enabled);
        assert!(!settings.allow_non_loopback);
    }
}
