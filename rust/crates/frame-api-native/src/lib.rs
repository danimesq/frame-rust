use napi_derive::napi;

/// Validate raw JSON-RPC request JSON using the reusable Rust API core.
///
/// Return values:
/// - 1: accepted payload
/// - 0: valid JSON, rejected payload
/// - -1: serde_json could not parse the input; JavaScript should use its
///   compatibility validator because JSON.parse has slightly different edges.
#[napi(js_name = "validatePayload")]
pub fn validate_payload(data: String) -> i32 {
    match frame_api_core::validate_jsonrpc_payload(&data) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}
