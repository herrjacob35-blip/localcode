// SPDX-License-Identifier: Apache-2.0
//! Language detection by filename, extension, and shebang.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Plain,
    Rust,
    Python,
    C,
    Json,
    Toml,
    Yaml,
    Shell,
    Markdown,
}

pub fn detect_language(path: &str, first_line: Option<&str>) -> Language {
    let file_name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    if let Some(line) = first_line {
        if line.starts_with("#!") {
            if line.contains("python") {
                return Language::Python;
            }
            if line.contains("sh") || line.contains("bash") || line.contains("zsh") {
                return Language::Shell;
            }
        }
    }

    match file_name
        .rsplit('.')
        .next()
        .unwrap_or(file_name)
        .to_ascii_lowercase()
        .as_str()
    {
        "rs" => Language::Rust,
        "py" | "pyw" => Language::Python,
        "c" | "h" | "cc" | "cpp" | "hpp" => Language::C,
        "json" => Language::Json,
        "toml" => Language::Toml,
        "yaml" | "yml" => Language::Yaml,
        "sh" | "bash" | "zsh" => Language::Shell,
        "md" | "markdown" => Language::Markdown,
        _ => {
            if matches!(file_name, "Makefile" | "Dockerfile") {
                Language::Shell
            } else {
                Language::Plain
            }
        }
    }
}
