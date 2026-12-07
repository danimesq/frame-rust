use std::cmp::Ordering;

/// JavaScript parseInt semantics used by the legacy account and transaction helpers.
/// The return value is an f64 because JavaScript parses integers into Number.
fn parse_js_int(value: Option<&str>) -> f64 {
    let Some(value) = value else {
        return f64::NAN;
    };

    let value = value.trim_start_matches(|character: char| {
        character.is_whitespace() || character == '\u{feff}'
    });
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
        .take_while(|character| character.to_digit(radix).is_some())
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

fn compare_difference(difference: f64) -> i32 {
    if difference.is_nan() || difference == 0.0 {
        0
    } else if difference > 0.0 {
        1
    } else {
        -1
    }
}

/// Compare account creation keys using the original JavaScript ordering rules.
/// A new account sorts before indexed accounts; within the new group the
/// timestamp is descending. Indexed accounts compare only their block number.
pub fn compare_accounts_by_creation(a_created: &str, b_created: &str) -> i32 {
    let mut a_parts = a_created.split(':');
    let mut b_parts = b_created.split(':');
    let a_block = a_parts.next().unwrap_or("");
    let b_block = b_parts.next().unwrap_or("");
    let a_local = parse_js_int(a_parts.next());
    let b_local = parse_js_int(b_parts.next());

    if a_block == "new" && b_block != "new" {
        return -1;
    }
    if b_block == "new" && a_block != "new" {
        return 1;
    }
    if a_block == "new" && b_block == "new" {
        return compare_difference(b_local - a_local);
    }

    compare_difference(parse_js_int(Some(b_block)) - parse_js_int(Some(a_block)))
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
        || !integer_part.chars().all(|character| character.is_ascii_digit())
        || !fraction_part.chars().all(|character| character.is_ascii_digit())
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

            let magnitude = compare_magnitudes(
                &a_integer,
                &a_fraction,
                &b_integer,
                &b_fraction,
            );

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
            | (DecimalValue::NegativeInfinity, DecimalValue::NegativeInfinity)
            | (DecimalValue::PositiveInfinity, DecimalValue::PositiveInfinity)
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
    [10.0, 420.0, 8453.0, 84531.0, 84532.0, 7777777.0, 11155420.0]
        .contains(&chain_id)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_account_creation_keys_with_legacy_priority() {
        assert_eq!(compare_accounts_by_creation("new:20", "10:999"), -1);
        assert_eq!(compare_accounts_by_creation("10:20", "new:1"), 1);
        assert_eq!(compare_accounts_by_creation("new:200", "new:100"), -1);
        assert_eq!(compare_accounts_by_creation("10:999", "20:1"), 1);
    }

    #[test]
    fn treats_nan_account_timestamps_as_equal() {
        assert_eq!(compare_accounts_by_creation("new:invalid", "new:also-invalid"), 0);
    }

    #[test]
    fn matches_already_lowercased_addresses_exactly() {
        assert!(has_address("0xabc", "0xabc"));
        assert!(!has_address("0xabc", "0xdef"));
    }

    #[test]
    fn compares_decimal_strings_without_float_precision_loss() {
        assert_eq!(
            compare_decimal_strings("10000000000000000000000000000000000001", "10000000000000000000000000000000000000"),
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
        assert_eq!(compare_balances_descending("Infinity", "Infinity", "1", "999"), 0);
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
}
