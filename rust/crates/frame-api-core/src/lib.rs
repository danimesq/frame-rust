use serde_json::{Map, Value};

/// Validate a JSON-RPC request using the legacy Frame payload rules.
///
/// This deliberately does not enforce the JSON-RPC version string "2.0".
/// The JavaScript implementation only required a string in the `jsonrpc`
/// field, so tightening that rule would be a breaking behavior change.
///
/// Returns:
/// - `Ok(true)` when the payload is accepted by the legacy validator.
/// - `Ok(false)` when valid JSON does not match the expected payload shape.
/// - `Err` when serde_json cannot parse the input. The Electron adapter uses
///   this distinction to fall back to JavaScript for syntax accepted by
///   JavaScript's JSON.parse but not represented by serde_json.
pub fn validate_jsonrpc_payload(data: &str) -> Result<bool, serde_json::Error> {
    let value: Value = serde_json::from_str(data)?;

    let Value::Object(payload) = value else {
        return Ok(false);
    };

    Ok(validate_payload_object(&payload))
}

fn validate_payload_object(payload: &Map<String, Value>) -> bool {
    let Some(id) = payload.get("id") else {
        return false;
    };
    let Some(method) = payload.get("method") else {
        return false;
    };
    let Some(jsonrpc) = payload.get("jsonrpc") else {
        return false;
    };

    let valid_id = matches!(id, Value::Number(_) | Value::String(_));
    let valid_jsonrpc = matches!(jsonrpc, Value::String(_));
    let valid_method = matches!(method, Value::String(_));

    let valid_params = match payload.get("params") {
        // The old wrapper replaced missing and all falsy params with [].
        None => true,
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
        Some(value) => is_javascript_falsy(value),
    };

    valid_id && valid_jsonrpc && valid_method && valid_params
}

fn is_javascript_falsy(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(value) => !*value,
        Value::Number(number) => number.as_f64() == Some(0.0),
        Value::String(value) => value.is_empty(),
        Value::Array(_) | Value::Object(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::validate_jsonrpc_payload;

    #[test]
    fn accepts_string_id_and_object_params() {
        let input = r#"{"id":"12","jsonrpc":"2.0","method":"eth_getBalance","params":{"asset":{"address":"0x912a"}}}"#;
        assert!(validate_jsonrpc_payload(input).unwrap());
    }

    #[test]
    fn accepts_numeric_id_and_array_params() {
        let input = r#"{"id":7,"jsonrpc":"2.0","method":"eth_chainId","params":[]}"#;
        assert!(validate_jsonrpc_payload(input).unwrap());
    }

    #[test]
    fn preserves_the_legacy_permissive_jsonrpc_string_rule() {
        let input = r#"{"id":0,"jsonrpc":"legacy","method":"","params":[]}"#;
        assert!(validate_jsonrpc_payload(input).unwrap());
    }

    #[test]
    fn accepts_missing_and_falsy_params_that_were_normalized_to_empty_arrays() {
        let fixtures = [
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId"}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":null}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":false}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":0}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":""}"#,
        ];

        for fixture in fixtures {
            assert!(validate_jsonrpc_payload(fixture).unwrap(), "{fixture}");
        }
    }

    #[test]
    fn rejects_missing_or_unsupported_ids() {
        let fixtures = [
            r#"{"jsonrpc":"2.0","method":"eth_chainId","params":[]}"#,
            r#"{"id":null,"jsonrpc":"2.0","method":"eth_chainId","params":[]}"#,
            r#"{"id":true,"jsonrpc":"2.0","method":"eth_chainId","params":[]}"#,
            r#"{"id":{},"jsonrpc":"2.0","method":"eth_chainId","params":[]}"#,
        ];

        for fixture in fixtures {
            assert!(!validate_jsonrpc_payload(fixture).unwrap(), "{fixture}");
        }
    }

    #[test]
    fn rejects_non_string_jsonrpc_or_method() {
        let fixtures = [
            r#"{"id":1,"jsonrpc":2,"method":"eth_chainId","params":[]}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":{},"params":[]}"#,
        ];

        for fixture in fixtures {
            assert!(!validate_jsonrpc_payload(fixture).unwrap(), "{fixture}");
        }
    }

    #[test]
    fn rejects_truthy_scalar_params() {
        let fixtures = [
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":"params"}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":1}"#,
            r#"{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":true}"#,
        ];

        for fixture in fixtures {
            assert!(!validate_jsonrpc_payload(fixture).unwrap(), "{fixture}");
        }
    }

    #[test]
    fn rejects_non_object_payloads_and_distinguishes_parse_errors() {
        for fixture in ["null", "[]", "false", "42", "\"rpc\""] {
            assert!(!validate_jsonrpc_payload(fixture).unwrap(), "{fixture}");
        }

        assert!(validate_jsonrpc_payload("{").is_err());
    }
}
