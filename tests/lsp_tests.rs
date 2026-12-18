// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn jsonrpc_request_and_notification_round_trip() {
        use localcode::json::Value;
        let request = localcode::lsp::jsonrpc::encode_request(7, "textDocument/hover", Value::Null)
            .expect("encode");
        let text = String::from_utf8(request).expect("UTF-8");
        assert!(text.contains("\"id\":7"));
        assert!(text.contains("\"method\":\"textDocument/hover\""));
        let notification = localcode::lsp::jsonrpc::encode_notification(
            "initialized",
            Value::Object(Default::default()),
        )
        .expect("notification");
        assert!(String::from_utf8(notification)
            .expect("UTF-8")
            .contains("\"method\":\"initialized\""));
    }

    #[test]
    fn capabilities_and_diagnostics_parse_minimal_shapes() {
        use localcode::json::Value;
        use std::collections::BTreeMap;
        let mut capabilities = BTreeMap::new();
        capabilities.insert("hoverProvider".to_owned(), Value::Bool(true));
        capabilities.insert("definitionProvider".to_owned(), Value::Bool(true));
        capabilities.insert(
            "completionProvider".to_owned(),
            Value::Object(BTreeMap::new()),
        );
        let mut root = BTreeMap::new();
        root.insert("capabilities".to_owned(), Value::Object(capabilities));
        let state = localcode::lsp::capabilities::Capabilities::from_initialize_result(
            &Value::Object(root),
        );
        assert!(state.hover && state.definition && state.completion);

        let mut diagnostic = BTreeMap::new();
        diagnostic.insert("severity".to_owned(), Value::Number(1.0));
        diagnostic.insert("message".to_owned(), Value::String("error".to_owned()));
        let mut range = BTreeMap::new();
        let mut start = BTreeMap::new();
        start.insert("line".to_owned(), Value::Number(2.0));
        start.insert("character".to_owned(), Value::Number(3.0));
        let mut end = BTreeMap::new();
        end.insert("line".to_owned(), Value::Number(2.0));
        end.insert("character".to_owned(), Value::Number(4.0));
        range.insert("start".to_owned(), Value::Object(start));
        range.insert("end".to_owned(), Value::Object(end));
        diagnostic.insert("range".to_owned(), Value::Object(range));
        let mut params = BTreeMap::new();
        params.insert(
            "diagnostics".to_owned(),
            Value::Array(vec![Value::Object(diagnostic)]),
        );
        let parsed = localcode::lsp::diagnostics::parse(&Value::Object(params));
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].message, "error");
    }
}
