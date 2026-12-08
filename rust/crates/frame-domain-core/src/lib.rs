use std::cmp::Ordering;

/// JavaScript parseInt semantics used by the legacy account and transaction helpers.
/// The return value is an f64 because JavaScript parses integers into Number.
fn parse_js_int(value: Option<&str>) -> f64 {
    let Some(value) = value else {
        return f64::NAN;
    };

    let value = value
        .trim_start_matches(|character: char| character.is_whitespace() || character == '\u{feff}');
    let (sign, value) = match value.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => match value.strip_prefix('+') {
            Some(rest) => (1.0, rest),
            None => (1.0, value),
        },
    };

    let (radix, digits) = if value.starts_with("0x") || value.starts_with("0X") {
        (16_u32, &value[2..])
    } else {
        (10_u32, value)
    };

    let valid_digits: String = digits
        .chars()
        .take_while(|character| character.is_digit(radix))
        .collect();

    if valid_digits.is_empty() {
        return f64::NAN;
    }

    if radix == 10 {
        let signed_digits = if sign < 0.0 {
            format!("-{valid_digits}")
        } else {
            valid_digits
        };
        return signed_digits.parse::<f64>().unwrap_or(f64::NAN);
    }

    let magnitude = valid_digits.chars().fold(0.0, |current, character| {
        current * 16.0 + character.to_digit(16).unwrap_or(0) as f64
    });

    sign * magnitude
}

/// Compare account creation keys using the original JavaScript ordering rules.
/// A new account sorts before indexed accounts; within the new group the
/// timestamp is descending. Indexed accounts compare only their block number.
/// The raw numeric difference is returned, including NaN for malformed keys.
pub fn compare_accounts_by_creation(a_created: &str, b_created: &str) -> f64 {
    let mut a_parts = a_created.split(':');
    let mut b_parts = b_created.split(':');
    let a_block = a_parts.next().unwrap_or("");
    let b_block = b_parts.next().unwrap_or("");
    let a_local = parse_js_int(a_parts.next());
    let b_local = parse_js_int(b_parts.next());

    if a_block == "new" && b_block != "new" {
        return -1.0;
    }
    if b_block == "new" && a_block != "new" {
        return 1.0;
    }
    if a_block == "new" && b_block == "new" {
        return b_local - a_local;
    }

    parse_js_int(Some(b_block)) - parse_js_int(Some(a_block))
}

/// Compare two already-normalized address strings.
pub fn has_address(lowercase_id: &str, lowercase_address: &str) -> bool {
    lowercase_id == lowercase_address
}

#[derive(Debug, PartialEq)]
enum DecimalValue {
    Nan,
    NegativeInfinity,
    Finite {
        negative: bool,
        integer: String,
        fraction: String,
    },
    PositiveInfinity,
}

fn parse_decimal(value: &str) -> DecimalValue {
    match value {
        "NaN" => return DecimalValue::Nan,
        "Infinity" | "+Infinity" => return DecimalValue::PositiveInfinity,
        "-Infinity" => return DecimalValue::NegativeInfinity,
        _ => {}
    }

    let (negative, unsigned) = if let Some(rest) = value.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = value.strip_prefix('+') {
        (false, rest)
    } else {
        (false, value)
    };

    let mut pieces = unsigned.split('.');
    let integer_part = pieces.next().unwrap_or("");
    let fraction_part = pieces.next().unwrap_or("");
    if pieces.next().is_some()
        || (integer_part.is_empty() && fraction_part.is_empty())
        || !integer_part
            .chars()
            .all(|character| character.is_ascii_digit())
        || !fraction_part
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return DecimalValue::Nan;
    }

    let integer = integer_part.trim_start_matches('0');
    let fraction = fraction_part.trim_end_matches('0');
    let integer = if integer.is_empty() { "0" } else { integer };
    let is_zero = integer == "0" && fraction.is_empty();

    DecimalValue::Finite {
        negative: negative && !is_zero,
        integer: integer.to_owned(),
        fraction: fraction.to_owned(),
    }
}

fn compare_magnitudes(
    a_integer: &str,
    a_fraction: &str,
    b_integer: &str,
    b_fraction: &str,
) -> Ordering {
    let integer_order = a_integer
        .len()
        .cmp(&b_integer.len())
        .then_with(|| a_integer.cmp(b_integer));

    if integer_order != Ordering::Equal {
        return integer_order;
    }

    let max_fraction_len = a_fraction.len().max(b_fraction.len());
    let mut a_fraction_padded = a_fraction.to_owned();
    let mut b_fraction_padded = b_fraction.to_owned();
    a_fraction_padded.push_str(&"0".repeat(max_fraction_len - a_fraction.len()));
    b_fraction_padded.push_str(&"0".repeat(max_fraction_len - b_fraction.len()));

    a_fraction_padded.cmp(&b_fraction_padded)
}

/// Exact decimal comparison for finite decimal strings, including values much
/// larger than f64. NaN compares equal because Array#sort treats a NaN
/// comparator result as zero in the legacy implementation.
pub fn compare_decimal_strings(a: &str, b: &str) -> Ordering {
    use DecimalValue::*;

    match (parse_decimal(a), parse_decimal(b)) {
        (Nan, _) | (_, Nan) => Ordering::Equal,
        (NegativeInfinity, NegativeInfinity) | (PositiveInfinity, PositiveInfinity) => {
            Ordering::Equal
        }
        (NegativeInfinity, _) | (_, PositiveInfinity) => Ordering::Less,
        (PositiveInfinity, _) | (_, NegativeInfinity) => Ordering::Greater,
        (
            Finite {
                negative: a_negative,
                integer: a_integer,
                fraction: a_fraction,
            },
            Finite {
                negative: b_negative,
                integer: b_integer,
                fraction: b_fraction,
            },
        ) => {
            if a_negative != b_negative {
                return if a_negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }

            let magnitude = compare_magnitudes(&a_integer, &a_fraction, &b_integer, &b_fraction);

            if a_negative {
                magnitude.reverse()
            } else {
                magnitude
            }
        }
    }
}

fn decimal_subtraction_is_nan(a: &str, b: &str) -> bool {
    matches!(
        (parse_decimal(a), parse_decimal(b)),
        (DecimalValue::Nan, _)
            | (_, DecimalValue::Nan)
            | (
                DecimalValue::NegativeInfinity,
                DecimalValue::NegativeInfinity
            )
            | (
                DecimalValue::PositiveInfinity,
                DecimalValue::PositiveInfinity
            )
    )
}

/// Array#sort comparator: descending total value, then descending token balance.
/// Inputs are decimal strings generated by BigNumber#toFixed in the JS boundary.
pub fn compare_balances_descending(
    a_total_value: &str,
    b_total_value: &str,
    a_balance: &str,
    b_balance: &str,
) -> i32 {
    // BigNumber subtraction returns NaN for NaN operands and equal infinities.
    // The old comparator then stopped without consulting the token balance.
    if decimal_subtraction_is_nan(a_total_value, b_total_value) {
        return 0;
    }

    let total_order = compare_decimal_strings(b_total_value, a_total_value);
    if total_order != Ordering::Equal {
        return match total_order {
            Ordering::Greater => 1,
            Ordering::Less => -1,
            Ordering::Equal => 0,
        };
    }

    match compare_decimal_strings(b_balance, a_balance) {
        Ordering::Greater => 1,
        Ordering::Less => -1,
        Ordering::Equal => 0,
    }
}

pub fn is_native_currency(address: &str, native_currency: &str) -> bool {
    address == native_currency
}

pub fn make_token_id(chain_id: &str, lowercase_address: &str) -> String {
    format!("{chain_id}:{lowercase_address}")
}

/// parseInt(type || '0') === 2, matching the legacy transaction helper.
pub fn type_supports_base_fee(transaction_type: &str) -> bool {
    let transaction_type = if transaction_type.is_empty() {
        "0"
    } else {
        transaction_type
    };

    parse_js_int(Some(transaction_type)) == 2.0
}

pub fn is_network_connected(primary_connected: bool, secondary_connected: bool) -> bool {
    primary_connected || secondary_connected
}

pub fn is_network_enabled(enabled: bool) -> bool {
    enabled
}

pub fn chain_uses_optimism_fees(chain_id: f64) -> bool {
    [10.0, 420.0, 8453.0, 84531.0, 84532.0, 7777777.0, 11155420.0].contains(&chain_id)
}

/// filter and properties are lowercased in JavaScript to retain JS Unicode
/// casing behavior. Splitting on a literal space preserves empty tokens.
pub fn match_filter(filter: &str, properties: &[String]) -> bool {
    if filter.is_empty() {
        return true;
    }

    filter
        .split(' ')
        .all(|item| properties.iter().any(|property| property.contains(item)))
}

pub fn is_non_zero_hex(value: &str) -> bool {
    !value.is_empty() && value != "0x" && value != "0x0"
}

/// A fee-history sample already decoded by the JavaScript RPC boundary.
#[derive(Clone, Debug)]
pub struct GasBlock {
    pub base_fee: f64,
    pub rewards: Vec<f64>,
    /// Exact JavaScript String(number) keys used by the old default Array#sort.
    /// Missing reward indices are treated as the string "undefined".
    pub reward_sort_keys: Vec<String>,
    pub gas_used_ratio: Option<f64>,
}

impl GasBlock {
    pub fn new(base_fee: f64, rewards: Vec<f64>, gas_used_ratio: Option<f64>) -> Self {
        let reward_sort_keys = rewards.iter().map(|reward| reward.to_string()).collect();
        Self {
            base_fee,
            rewards,
            reward_sort_keys,
            gas_used_ratio,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GasFeeEstimate {
    pub next_base_fee: f64,
    pub max_base_fee_per_gas: f64,
    pub max_priority_fee_per_gas: f64,
    pub max_fee_per_gas: f64,
}

fn calculate_gas_reward(blocks: &[GasBlock], percentile_band: usize, average_method: &str) -> f64 {
    let recent_blocks = 10_usize;
    let all_blocks = blocks.len();
    let strategies = [
        (0.1, 0.9, recent_blocks),
        (0.1, 1.05, recent_blocks),
        (0.1, 1.05, all_blocks),
        (0.0, f64::MAX, recent_blocks),
        (0.0, f64::MAX, all_blocks),
    ];

    let mut eligible: Vec<&GasBlock> = Vec::new();
    for (min_ratio, max_ratio, sample_size) in strategies {
        let take = sample_size.min(blocks.len());
        let start = blocks.len() - take;
        let candidate: Vec<&GasBlock> = blocks[start..]
            .iter()
            .filter(|block| {
                let ratio = block.gas_used_ratio.unwrap_or(f64::NAN);
                ratio > min_ratio && ratio <= max_ratio
            })
            .collect();
        if !candidate.is_empty() {
            eligible = candidate;
            break;
        }
    }

    let mut rewards: Vec<(String, f64)> = eligible
        .iter()
        .map(|block| {
            let index = percentile_band.min(block.rewards.len().saturating_sub(1));
            let value = block.rewards.get(index).copied().unwrap_or(f64::NAN);
            let sort_key = block
                .reward_sort_keys
                .get(index)
                .cloned()
                .unwrap_or_else(|| "undefined".to_owned());
            (sort_key, value)
        })
        .collect();

    if average_method == "average" {
        let sum = rewards.iter().fold(0.0, |total, reward| total + reward.1);
        return (sum / rewards.len() as f64).floor();
    }

    // JavaScript computes String(number) before its default Array#sort.
    // Receive those exact keys from the JS boundary to preserve exponent
    // formatting and undefined entries as well as ordinary wei values.
    rewards.sort_by(|a, b| a.0.cmp(&b.0));
    let median = rewards
        .get(rewards.len() / 2)
        .map(|reward| reward.1)
        .unwrap_or(f64::NAN);
    let last_block_fee = blocks
        .last()
        .and_then(|block| block.rewards.first())
        .copied()
        .unwrap_or(f64::NAN);

    if median == 0.0 || median.is_nan() {
        last_block_fee
    } else {
        median
    }
}

/// Reproduces Frame's default, Polygon, and OP Stack fee-history algorithms.
/// The minimum priority fee is supplied only for Polygon's 30 gwei floor.
pub fn calculate_gas_fees(
    blocks: &[GasBlock],
    percentile_band: usize,
    average_method: &str,
    minimum_priority_fee: Option<f64>,
) -> GasFeeEstimate {
    let next_base_fee = blocks
        .last()
        .map(|block| block.base_fee)
        .unwrap_or(f64::NAN);
    let calculated_base_fee = (next_base_fee * 1.125 * 1.125).ceil();

    // The final history entry carries the next base fee, not a reward sample.
    let history_len = blocks.len().saturating_sub(1);
    let mut priority_fee =
        calculate_gas_reward(&blocks[..history_len], percentile_band, average_method);

    if let Some(minimum) = minimum_priority_fee {
        priority_fee = if priority_fee.is_nan() {
            f64::NAN
        } else if priority_fee < minimum {
            minimum
        } else {
            priority_fee
        };
    }

    GasFeeEstimate {
        next_base_fee,
        max_base_fee_per_gas: calculated_base_fee,
        max_priority_fee_per_gas: priority_fee,
        max_fee_per_gas: calculated_base_fee + priority_fee,
    }
}

/// The JavaScript source uses parseInt(chainId) without an explicit radix.
pub fn max_fee_for_chain(chain_id: &str) -> f64 {
    let chain_id = parse_js_int(Some(chain_id));
    if [
        1.0, 3.0, 4.0, 5.0, 6.0, 10.0, 42.0, 61.0, 62.0, 63.0, 69.0, 8453.0, 42161.0, 421611.0,
        7777777.0,
    ]
    .contains(&chain_id)
    {
        return 2.0 * 1e18;
    }
    if [250.0, 4002.0].contains(&chain_id) {
        return 250.0 * 1e18;
    }
    50.0 * 1e18
}

fn parse_js_int_radix_16(value: &str) -> f64 {
    let value = value
        .trim_start_matches(|character: char| character.is_whitespace() || character == '\u{feff}');
    let (sign, value) = match value.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => match value.strip_prefix('+') {
            Some(rest) => (1.0, rest),
            None => (1.0, value),
        },
    };
    let value = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .unwrap_or(value);
    let digits: String = value
        .chars()
        .take_while(|character| character.is_ascii_hexdigit())
        .collect();
    if digits.is_empty() {
        return f64::NAN;
    }
    let magnitude = digits.chars().fold(0.0, |current, character| {
        current * 16.0 + character.to_digit(16).unwrap_or(0) as f64
    });
    sign * magnitude
}

/// Mirrors feeTotalOverMax, including radix-16 parseInt and IEEE-754 math.
pub fn fee_total_over_max(
    uses_base_fee: bool,
    max_fee_per_gas: &str,
    gas_price: &str,
    gas_limit: &str,
    max_total_fee: f64,
) -> bool {
    let fee_value = if uses_base_fee {
        parse_js_int_radix_16(max_fee_per_gas)
    } else {
        parse_js_int_radix_16(gas_price)
    };
    let gas_limit = parse_js_int_radix_16(gas_limit);
    fee_value * gas_limit > max_total_fee
}

/// Return the legacy transaction classification as a stable small integer:
/// 0 deployment, 1 external data, 2 contract call, 3 native transfer.
pub fn classify_transaction(
    has_to: bool,
    data_length: u32,
    data: &str,
    recipient_type: &str,
) -> u32 {
    if !has_to {
        return 0;
    }
    if recipient_type == "external" && data_length > 2 {
        return 1;
    }
    if is_non_zero_hex(data) && recipient_type != "external" {
        return 2;
    }
    3
}

/// Firmware compatibility for EIP-1559 signers. Model normalization is done in
/// JavaScript first so its Unicode lowercase behavior remains authoritative.
pub fn signer_supports_london(
    signer_type: &str,
    major: f64,
    minor: f64,
    patch: f64,
    normalized_model: &str,
) -> bool {
    match signer_type {
        "seed" | "ring" => true,
        "ledger" => major >= 2.0 || (major >= 1.0 && minor >= 9.0),
        "lattice" => major >= 1.0 || minor >= 11.0,
        "trezor" => {
            if normalized_model == "trezor one" {
                major >= 2.0 || (major >= 1.0 && (minor > 10.0 || (minor == 10.0 && patch >= 4.0)))
            } else {
                major >= 3.0
                    || (major == 2.0 && minor >= 5.0)
                    || (major == 2.0 && minor == 4.0 && patch >= 2.0)
            }
        }
        _ => false,
    }
}

pub fn is_london_transaction(transaction_type: &str) -> bool {
    transaction_type == "0x2"
}

fn parse_integer_to_nibbles(value: &str) -> Option<(bool, Vec<u8>)> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let (negative, value) = if let Some(rest) = value.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = value.strip_prefix('+') {
        (false, rest)
    } else {
        (false, value)
    };
    let (radix, digits) = if let Some(rest) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        (16_u32, rest)
    } else {
        (10_u32, value)
    };
    if digits.is_empty() {
        return None;
    }

    let mut nibbles = vec![0_u8];
    for character in digits.chars() {
        let digit = character.to_digit(radix)? as u8;
        let mut carry = digit as u16;
        for nibble in &mut nibbles {
            let value = (*nibble as u16) * radix as u16 + carry;
            *nibble = (value & 0x0f) as u8;
            carry = value >> 4;
        }
        while carry > 0 {
            nibbles.push((carry & 0x0f) as u8);
            carry >>= 4;
        }
    }
    while nibbles.len() > 1 && nibbles.last() == Some(&0) {
        nibbles.pop();
    }
    let is_zero = nibbles.iter().all(|digit| *digit == 0);
    Some((negative && !is_zero, nibbles))
}

fn compare_nibbles(a: &[u8], b: &[u8]) -> Ordering {
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

fn add_nibbles(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0_u8;
    for index in 0..a.len().max(b.len()) {
        let value = a.get(index).copied().unwrap_or(0) + b.get(index).copied().unwrap_or(0) + carry;
        result.push(value & 0x0f);
        carry = value >> 4;
    }
    if carry > 0 {
        result.push(carry);
    }
    result
}

fn subtract_nibbles(larger: &[u8], smaller: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(larger.len());
    let mut borrow = 0_i8;
    for (index, larger_digit) in larger.iter().copied().enumerate() {
        let mut value =
            larger_digit as i8 - smaller.get(index).copied().unwrap_or(0) as i8 - borrow;
        if value < 0 {
            value += 16;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(value as u8);
    }
    while result.len() > 1 && result.last() == Some(&0) {
        result.pop();
    }
    result
}

fn nibbles_to_hex(nibbles: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    nibbles
        .iter()
        .rev()
        .map(|digit| HEX[*digit as usize] as char)
        .collect()
}

/// Exact integer addition for BigNumber-compatible decimal or 0x-prefixed hex
/// fee values. Unsupported forms return None so TypeScript can use BigNumber.
pub fn add_fee_values_as_hex(a: &str, b: &str) -> Option<String> {
    let (a_negative, a_digits) = parse_integer_to_nibbles(a)?;
    let (b_negative, b_digits) = parse_integer_to_nibbles(b)?;

    let (negative, result) = if a_negative == b_negative {
        (a_negative, add_nibbles(&a_digits, &b_digits))
    } else {
        match compare_nibbles(&a_digits, &b_digits) {
            Ordering::Greater => (a_negative, subtract_nibbles(&a_digits, &b_digits)),
            Ordering::Less => (b_negative, subtract_nibbles(&b_digits, &a_digits)),
            Ordering::Equal => (false, vec![0]),
        }
    };
    let hex = nibbles_to_hex(&result);
    Some(if negative { format!("-{hex}") } else { hex })
}

/// Identifies the current EIP-2612 Permit schema used by Frame.
/// Properties contains [name, type] pairs from types.Permit.
pub fn identifies_eip2612_permit(
    properties: &[(String, String)],
    message_fields: &[String],
    domain_fields: &[String],
) -> bool {
    const REQUIRED: [(&str, &str); 5] = [
        ("owner", "address"),
        ("spender", "address"),
        ("value", "uint256"),
        ("nonce", "uint256"),
        ("deadline", "uint256"),
    ];
    properties.len() == REQUIRED.len()
        && REQUIRED.iter().all(|(name, property_type)| {
            properties.iter().any(|(actual_name, actual_type)| {
                actual_name == name && actual_type == property_type
            })
        })
        && REQUIRED
            .iter()
            .all(|(name, _)| message_fields.iter().any(|field| field == name))
        && ["chainId", "verifyingContract"]
            .iter()
            .all(|field| domain_fields.iter().any(|actual| actual == field))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_account_creation_keys_with_legacy_priority() {
        assert_eq!(compare_accounts_by_creation("new:20", "10:999"), -1.0);
        assert_eq!(compare_accounts_by_creation("10:20", "new:1"), 1.0);
        assert_eq!(compare_accounts_by_creation("new:200", "new:100"), -100.0);
        assert_eq!(compare_accounts_by_creation("10:999", "20:1"), 10.0);
    }

    #[test]
    fn treats_nan_account_timestamps_as_equal() {
        assert!(compare_accounts_by_creation("new:invalid", "new:also-invalid").is_nan());
    }

    #[test]
    fn matches_already_lowercased_addresses_exactly() {
        assert!(has_address("0xabc", "0xabc"));
        assert!(!has_address("0xabc", "0xdef"));
    }

    #[test]
    fn compares_decimal_strings_without_float_precision_loss() {
        assert_eq!(
            compare_decimal_strings(
                "10000000000000000000000000000000000001",
                "10000000000000000000000000000000000000",
            ),
            Ordering::Greater
        );
        assert_eq!(compare_decimal_strings("1.2300", "1.23"), Ordering::Equal);
        assert_eq!(compare_decimal_strings("-10.5", "-10.25"), Ordering::Less);
        assert_eq!(compare_decimal_strings("NaN", "1"), Ordering::Equal);
    }

    #[test]
    fn sorts_balances_by_total_value_then_token_balance() {
        assert_eq!(compare_balances_descending("10", "100", "5", "6"), 1);
        assert_eq!(compare_balances_descending("100", "100", "20", "10"), -1);
        assert_eq!(compare_balances_descending("100", "100", "10", "10"), 0);
        assert_eq!(compare_balances_descending("NaN", "5", "1", "999"), 0);
        assert_eq!(
            compare_balances_descending("Infinity", "Infinity", "1", "999"),
            0
        );
    }

    #[test]
    fn identifies_native_currency_and_builds_token_ids() {
        assert!(is_native_currency("0xnative", "0xnative"));
        assert!(!is_native_currency("0xNative", "0xnative"));
        assert_eq!(make_token_id("1", "0xabc"), "1:0xabc");
    }

    #[test]
    fn detects_only_transaction_type_two_using_parse_int_rules() {
        for value in ["0x2", "2", "2abc", "02"] {
            assert!(type_supports_base_fee(value), "{value}");
        }
        for value in ["", "0", "0x0", "1", "0x1", "3", "0b10"] {
            assert!(!type_supports_base_fee(value), "{value}");
        }
    }

    #[test]
    fn classifies_network_states_and_optimism_fee_chains() {
        assert!(is_network_connected(true, false));
        assert!(is_network_connected(false, true));
        assert!(!is_network_connected(false, false));
        assert!(is_network_enabled(true));
        assert!(!is_network_enabled(false));

        for chain_id in [10.0, 420.0, 8453.0, 84531.0, 84532.0, 7777777.0, 11155420.0] {
            assert!(chain_uses_optimism_fees(chain_id));
        }
        assert!(!chain_uses_optimism_fees(1.0));
        assert!(!chain_uses_optimism_fees(f64::NAN));
    }

    #[test]
    fn matches_each_filter_word_against_any_property() {
        let properties = vec!["one".to_owned(), "two".to_owned(), "three four".to_owned()];
        assert!(match_filter("one two three", &properties));
        assert!(!match_filter("one missing", &properties));
        assert!(match_filter("", &[]));
        assert!(!match_filter("word", &[]));
    }

    #[test]
    fn detects_only_nonempty_nonzero_hex_sentinels() {
        assert!(!is_non_zero_hex(""));
        assert!(!is_non_zero_hex("0x"));
        assert!(!is_non_zero_hex("0x0"));
        assert!(is_non_zero_hex("0x00"));
        assert!(is_non_zero_hex("0X0"));
        assert!(is_non_zero_hex("0x1"));
    }

    #[test]
    fn calculates_gas_fees_with_legacy_sampling_and_sort_order() {
        let blocks = vec![
            GasBlock::new(8.0, vec![1_000_000_000.0], Some(0.18)),
            GasBlock::new(8.0, vec![2_000_000_000.0], Some(0.23)),
            GasBlock::new(8.0, vec![1_000_000_000.0], Some(0.17)),
            GasBlock::new(182.0, vec![], None),
        ];
        let fees = calculate_gas_fees(&blocks, 0, "median", None);
        assert_eq!(fees.next_base_fee, 182.0);
        assert_eq!(fees.max_base_fee_per_gas, 231.0);
        assert_eq!(fees.max_priority_fee_per_gas, 1_000_000_000.0);
        assert_eq!(fees.max_fee_per_gas, 1_000_000_231.0);
    }

    #[test]
    fn keeps_javascript_default_lexical_reward_sorting() {
        let blocks = vec![
            GasBlock::new(1.0, vec![2.0], Some(0.5)),
            GasBlock::new(1.0, vec![10.0], Some(0.5)),
            GasBlock::new(1.0, vec![3.0], Some(0.5)),
            GasBlock::new(9.0, vec![], None),
        ];
        let fees = calculate_gas_fees(&blocks, 0, "median", None);
        // Lexical order is ["10", "2", "3"], so the selected median is 2.
        assert_eq!(fees.max_priority_fee_per_gas, 2.0);
    }

    #[test]
    fn uses_exact_javascript_number_strings_for_extreme_fee_medians() {
        let blocks = vec![
            GasBlock {
                base_fee: 1.0,
                rewards: vec![2.0],
                reward_sort_keys: vec!["2".to_owned()],
                gas_used_ratio: Some(0.5),
            },
            GasBlock {
                base_fee: 1.0,
                rewards: vec![150.0],
                reward_sort_keys: vec!["150".to_owned()],
                gas_used_ratio: Some(0.5),
            },
            GasBlock {
                base_fee: 1.0,
                rewards: vec![1e21],
                reward_sort_keys: vec!["1e+21".to_owned()],
                gas_used_ratio: Some(0.5),
            },
            GasBlock::new(9.0, vec![], None),
        ];
        let fees = calculate_gas_fees(&blocks, 0, "median", None);
        // JS lexical keys sort as ["150", "1e+21", "2"], so the median is 1e21.
        // Rust's expanded decimal rendering would place 1e21 before "150".
        assert_eq!(fees.max_priority_fee_per_gas, 1e21);
    }

    #[test]
    fn applies_polygon_minimum_priority_fee_without_changing_other_fees() {
        let blocks = vec![
            GasBlock::new(8.0, vec![1_000_000_000.0], Some(0.5)),
            GasBlock::new(182.0, vec![], None),
        ];
        let fees = calculate_gas_fees(&blocks, 0, "median", Some(30e9));
        assert_eq!(fees.max_priority_fee_per_gas, 30e9);
        assert_eq!(fees.max_fee_per_gas, fees.max_base_fee_per_gas + 30e9);
    }

    #[test]
    fn preserves_chain_fee_caps_and_hex_fee_threshold_math() {
        assert_eq!(max_fee_for_chain("0x1"), 2.0 * 1e18);
        assert_eq!(max_fee_for_chain("250"), 250.0 * 1e18);
        assert_eq!(max_fee_for_chain("999"), 50.0 * 1e18);
        assert!(fee_total_over_max(true, "0x10", "", "0x10", 255.0));
        assert!(!fee_total_over_max(false, "", "0x10", "0x10", 256.0));
    }

    #[test]
    fn classifies_transactions_using_the_existing_precedence() {
        assert_eq!(classify_transaction(false, 10, "0x6080", "unknown"), 0);
        assert_eq!(classify_transaction(true, 4, "0x12", "external"), 1);
        assert_eq!(classify_transaction(true, 4, "0x12", "contract"), 2);
        assert_eq!(classify_transaction(true, 2, "0x", "external"), 3);
        assert_eq!(classify_transaction(true, 3, "0x0", "external"), 1);
    }

    #[test]
    fn matches_signer_firmware_compatibility_boundaries() {
        assert!(signer_supports_london("seed", 0.0, 0.0, 0.0, ""));
        assert!(signer_supports_london("ring", 0.0, 0.0, 0.0, ""));
        assert!(!signer_supports_london("ledger", 1.0, 8.9, 9.0, ""));
        assert!(signer_supports_london("ledger", 1.0, 9.0, 0.0, ""));
        assert!(!signer_supports_london(
            "trezor",
            1.0,
            10.0,
            3.0,
            "trezor one"
        ));
        assert!(signer_supports_london(
            "trezor",
            1.0,
            10.0,
            4.0,
            "trezor one"
        ));
        assert!(!signer_supports_london("trezor", 2.0, 4.0, 1.0, "trezor t"));
        assert!(signer_supports_london("trezor", 2.0, 4.0, 2.0, "trezor t"));
        assert!(!signer_supports_london("lattice", 0.0, 10.0, 0.0, ""));
        assert!(signer_supports_london("lattice", 0.0, 11.0, 0.0, ""));
        assert!(!signer_supports_london("unknown", 9.0, 9.0, 9.0, ""));
    }

    #[test]
    fn adds_decimal_and_hex_fee_values_without_float_rounding() {
        assert_eq!(add_fee_values_as_hex("0x1a", "0x2").as_deref(), Some("1c"));
        assert_eq!(
            add_fee_values_as_hex("9007199254740993", "9007199254740993").as_deref(),
            Some("40000000000002")
        );
        assert_eq!(add_fee_values_as_hex("0x10", "-0x1").as_deref(), Some("f"));
        assert_eq!(add_fee_values_as_hex("not-a-number", "0x1"), None);
    }

    #[test]
    fn identifies_only_the_required_eip2612_permit_shape() {
        let properties = vec![
            ("owner".to_owned(), "address".to_owned()),
            ("spender".to_owned(), "address".to_owned()),
            ("value".to_owned(), "uint256".to_owned()),
            ("nonce".to_owned(), "uint256".to_owned()),
            ("deadline".to_owned(), "uint256".to_owned()),
        ];
        let message = ["owner", "spender", "value", "nonce", "deadline"].map(str::to_owned);
        let domain = ["chainId", "verifyingContract"].map(str::to_owned);
        assert!(identifies_eip2612_permit(&properties, &message, &domain));
        assert!(!identifies_eip2612_permit(
            &properties[..4],
            &message,
            &domain
        ));
        assert!(!identifies_eip2612_permit(
            &properties,
            &message[..4],
            &domain
        ));
        assert!(!identifies_eip2612_permit(
            &properties,
            &message,
            &domain[..1]
        ));
    }
}
