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


#[napi(object)]
pub struct NativeGasBlock {
    pub base_fee: f64,
    pub rewards: Vec<f64>,
    pub reward_sort_keys: Vec<String>,
    pub gas_used_ratio: Option<f64>,
}

#[napi(object)]
pub struct NativeGasFeeEstimate {
    pub next_base_fee: f64,
    pub max_base_fee_per_gas: f64,
    pub max_priority_fee_per_gas: f64,
    pub max_fee_per_gas: f64,
}

#[napi(js_name = "calculateGasFees")]
pub fn calculate_gas_fees(
    blocks: Vec<NativeGasBlock>,
    percentile_band: u32,
    average_method: String,
    minimum_priority_fee_per_gas: Option<f64>,
) -> NativeGasFeeEstimate {
    let blocks: Vec<frame_domain_core::GasBlock> = blocks
        .into_iter()
        .map(|block| frame_domain_core::GasBlock {
            base_fee: block.base_fee,
            rewards: block.rewards,
            reward_sort_keys: block.reward_sort_keys,
            gas_used_ratio: block.gas_used_ratio,
        })
        .collect();
    let fees = frame_domain_core::calculate_gas_fees(
        &blocks,
        percentile_band as usize,
        &average_method,
        minimum_priority_fee_per_gas,
    );
    NativeGasFeeEstimate {
        next_base_fee: fees.next_base_fee,
        max_base_fee_per_gas: fees.max_base_fee_per_gas,
        max_priority_fee_per_gas: fees.max_priority_fee_per_gas,
        max_fee_per_gas: fees.max_fee_per_gas,
    }
}

#[napi(js_name = "maxFeeForChain")]
pub fn max_fee_for_chain(chain_id: String) -> f64 {
    frame_domain_core::max_fee_for_chain(&chain_id)
}

#[napi(js_name = "feeTotalOverMax")]
pub fn fee_total_over_max(
    uses_base_fee: bool,
    max_fee_per_gas: String,
    gas_price: String,
    gas_limit: String,
    max_total_fee: f64,
) -> bool {
    frame_domain_core::fee_total_over_max(
        uses_base_fee,
        &max_fee_per_gas,
        &gas_price,
        &gas_limit,
        max_total_fee,
    )
}

#[napi(js_name = "classifyTransaction")]
pub fn classify_transaction(
    has_to: bool,
    data_length: u32,
    data: String,
    recipient_type: String,
) -> u32 {
    frame_domain_core::classify_transaction(has_to, data_length, &data, &recipient_type)
}

#[napi(js_name = "signerSupportsLondon")]
pub fn signer_supports_london(
    signer_type: String,
    major: f64,
    minor: f64,
    patch: f64,
    normalized_model: String,
) -> bool {
    frame_domain_core::signer_supports_london(
        &signer_type,
        major,
        minor,
        patch,
        &normalized_model,
    )
}

#[napi(js_name = "isLondonTransaction")]
pub fn is_london_transaction(transaction_type: String) -> bool {
    frame_domain_core::is_london_transaction(&transaction_type)
}

#[napi(js_name = "addFeeValuesAsHex")]
pub fn add_fee_values_as_hex(a: String, b: String) -> Option<String> {
    frame_domain_core::add_fee_values_as_hex(&a, &b)
}

#[napi(js_name = "identifiesEip2612Permit")]
pub fn identifies_eip2612_permit(
    properties: Vec<Vec<String>>,
    message_fields: Vec<String>,
    domain_fields: Vec<String>,
) -> bool {
    let mut pairs = Vec::with_capacity(properties.len());
    for mut property in properties {
        if property.len() != 2 {
            return false;
        }
        let name = property.remove(0);
        let property_type = property.remove(0);
        pairs.push((name, property_type));
    }

    frame_domain_core::identifies_eip2612_permit(
        &pairs,
        &message_fields,
        &domain_fields,
    )
}
