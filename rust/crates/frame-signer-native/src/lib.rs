use napi_derive::napi;

/// Resolve an exact Frame signer type.
#[napi(js_name = "getSignerType")]
pub fn get_signer_type(type_value: String) -> Option<String> {
    frame_signer_core::get_signer_type(&type_value).map(str::to_owned)
}

/// Check whether a JavaScript-lowercased type is a hot signer.
#[napi(js_name = "isHotSigner")]
pub fn is_hot_signer(lowercase_type: String) -> bool {
    frame_signer_core::is_hot_signer(&lowercase_type)
}

/// Check whether a JavaScript-lowercased type is a hardware signer.
#[napi(js_name = "isHardwareSigner")]
pub fn is_hardware_signer(lowercase_type: String) -> bool {
    frame_signer_core::is_hardware_signer(&lowercase_type)
}

/// Check whether the signer status is exactly ready.
#[napi(js_name = "isSignerReady")]
pub fn is_signer_ready(status: String) -> bool {
    frame_signer_core::is_signer_ready(&status)
}

/// Return indices for unavailable signers while leaving JS objects untouched.
#[napi(js_name = "findUnavailableSignerIndices")]
pub fn find_unavailable_signer_indices(
    requested_type: String,
    lowercased_requested_type: String,
    signer_types: Vec<String>,
    signer_statuses: Vec<String>,
) -> Vec<u32> {
    frame_signer_core::find_unavailable_signer_indices(
        &requested_type,
        &lowercased_requested_type,
        &signer_types,
        &signer_statuses,
    )
}
