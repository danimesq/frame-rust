use napi_derive::napi;

#[napi(js_name = "accountHasAddress")]
pub fn account_has_address(lowercase_id: String, lowercase_address: String) -> bool {
    frame_domain_core::has_address(&lowercase_id, &lowercase_address)
}

#[napi(js_name = "accountSort")]
pub fn account_sort(a_created: String, b_created: String) -> f64 {
    frame_domain_core::compare_accounts_by_creation(&a_created, &b_created)
}

#[napi(js_name = "compareBalanceSort")]
pub fn compare_balance_sort(
    a_total_value: String,
    b_total_value: String,
    a_balance: String,
    b_balance: String,
) -> i32 {
    frame_domain_core::compare_balances_descending(
        &a_total_value,
        &b_total_value,
        &a_balance,
        &b_balance,
    )
}

#[napi(js_name = "isNativeCurrency")]
pub fn is_native_currency(address: String, native_currency: String) -> bool {
    frame_domain_core::is_native_currency(&address, &native_currency)
}

#[napi(js_name = "makeTokenId")]
pub fn make_token_id(chain_id: String, lowercase_address: String) -> String {
    frame_domain_core::make_token_id(&chain_id, &lowercase_address)
}

#[napi(js_name = "typeSupportsBaseFee")]
pub fn type_supports_base_fee(transaction_type: String) -> bool {
    frame_domain_core::type_supports_base_fee(&transaction_type)
}

#[napi(js_name = "isNetworkConnected")]
pub fn is_network_connected(primary_connected: bool, secondary_connected: bool) -> bool {
    frame_domain_core::is_network_connected(primary_connected, secondary_connected)
}

#[napi(js_name = "isNetworkEnabled")]
pub fn is_network_enabled(enabled: bool) -> bool {
    frame_domain_core::is_network_enabled(enabled)
}

#[napi(js_name = "chainUsesOptimismFees")]
pub fn chain_uses_optimism_fees(chain_id: f64) -> bool {
    frame_domain_core::chain_uses_optimism_fees(chain_id)
}

#[napi(js_name = "matchFilter")]
pub fn match_filter(filter: String, properties: Vec<String>) -> bool {
    frame_domain_core::match_filter(&filter, &properties)
}

#[napi(js_name = "isNonZeroHex")]
pub fn is_non_zero_hex(value: String) -> bool {
    frame_domain_core::is_non_zero_hex(&value)
}
