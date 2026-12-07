use napi_derive::napi;

/// Check whether the existing request state can still be cancelled.
#[napi(js_name = "isCancelableRequest")]
pub fn is_cancelable_request(status: String) -> bool {
    frame_request_core::is_cancelable_request(&status)
}

/// Check whether a request is a signature request.
#[napi(js_name = "isSignatureRequest")]
pub fn is_signature_request(request_type: String) -> bool {
    frame_request_core::is_signature_request(&request_type)
}

/// Check whether a request is a transaction request.
#[napi(js_name = "isTransactionRequest")]
pub fn is_transaction_request(request_type: String) -> bool {
    frame_request_core::is_transaction_request(&request_type)
}

/// Check whether a signature request contains typed message data.
#[napi(js_name = "isTypedMessageSignatureRequest")]
pub fn is_typed_message_signature_request(request_type: String) -> bool {
    frame_request_core::is_typed_message_signature_request(&request_type)
}

/// Resolve an account-request title, returning undefined for unknown types.
#[napi(js_name = "accountViewTitle")]
pub fn account_view_title(request_type: String) -> Option<String> {
    frame_request_core::account_view_title(&request_type).map(str::to_owned)
}
