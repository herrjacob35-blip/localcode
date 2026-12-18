// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn parses_writes_and_resolves_nested_values() {
        let value = localcode::json::parse(r#"{"a":[1,true,"x"],"b":{"~key":2}}"#).expect("JSON");
        assert_eq!(
            localcode::json::pointer::resolve(&value, "/a/2").expect("pointer"),
            &localcode::json::Value::String("x".to_owned())
        );
        assert_eq!(
            localcode::json::pointer::resolve(&value, "/b/~0key").expect("escaped pointer"),
            &localcode::json::Value::Number(2.0)
        );
        let text = localcode::json::write(&value).expect("write");
        assert!(text.contains("\"a\":["));
    }

    #[test]
    fn rejects_deep_or_malformed_json() {
        assert!(localcode::json::parse("{").is_err());
        let deep = "[".repeat(65) + "0" + &"]".repeat(65);
        assert!(localcode::json::parse(&deep).is_err());
    }
}
