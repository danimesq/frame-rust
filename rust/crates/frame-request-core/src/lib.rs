/// Request statuses that are terminal and cannot be cancelled.
const NON_CANCELABLE_STATUSES: [&str; 7] = [
    "sent",
    "sending",
    "verifying",
    "confirming",
    "confirmed",
    "error",
    "declined",
];

/// Return whether a request can still be cancelled.
///
/// Matching is intentionally case-sensitive, just like the original
/// TypeScript implementation.
pub fn is_cancelable_request(status: &str) -> bool {
    !NON_CANCELABLE_STATUSES.contains(&status)
}

/// Return whether the request type represents a message or typed-data signature.
pub fn is_signature_request(request_type: &str) -> bool {
    matches!(request_type, "sign" | "signTypedData" | "signErc20Permit")
}

/// Return whether the request type represents a transaction.
pub fn is_transaction_request(request_type: &str) -> bool {
    request_type == "transaction"
}

/// Return whether the signature request contains typed message data.
pub fn is_typed_message_signature_request(request_type: &str) -> bool {
    matches!(request_type, "signTypedData" | "signErc20Permit")
}

/// Resolve the existing account-request view title for a request type.
///
/// Unknown types deliberately return `None`; the JavaScript wrapper retains
/// its typed `Record<RequestType, string>` fallback for the known request set.
pub fn account_view_title(request_type: &str) -> Option<&'static str> {
    match request_type {
        "sign" => Some("Sign Message"),
        "signTypedData" => Some("Sign Data"),
        "signErc20Permit" => Some("Sign Token Permit"),
        "transaction" => Some("Sign Transaction"),
        "access" => Some("Account Access"),
        "addChain" => Some("Add Chain"),
        "switchChain" => Some("Switch Chain"),
        "addToken" => Some("Add Token"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        account_view_title, is_cancelable_request, is_signature_request, is_transaction_request,
        is_typed_message_signature_request,
    };

    #[test]
    fn preserves_the_exact_non_cancelable_status_set() {
        for status in [
            "sent",
            "sending",
            "verifying",
            "confirming",
            "confirmed",
            "error",
            "declined",
        ] {
            assert!(!is_cancelable_request(status), "{status}");
        }

        for status in ["", "pending", "success", "Sent", "cancelled"] {
            assert!(is_cancelable_request(status), "{status}");
        }
    }

    #[test]
    fn classifies_signature_request_types() {
        for request_type in ["sign", "signTypedData", "signErc20Permit"] {
            assert!(is_signature_request(request_type), "{request_type}");
        }

        for request_type in ["transaction", "access", "addChain", "unknown", "Sign"] {
            assert!(!is_signature_request(request_type), "{request_type}");
        }
    }

    #[test]
    fn classifies_transaction_requests_by_exact_type() {
        assert!(is_transaction_request("transaction"));
        assert!(!is_transaction_request("Transaction"));
        assert!(!is_transaction_request("sign"));
    }

    #[test]
    fn classifies_typed_message_signature_request_types() {
        for request_type in ["signTypedData", "signErc20Permit"] {
            assert!(
                is_typed_message_signature_request(request_type),
                "{request_type}"
            );
        }

        for request_type in ["sign", "transaction", "unknown"] {
            assert!(
                !is_typed_message_signature_request(request_type),
                "{request_type}"
            );
        }
    }

    #[test]
    fn maps_every_existing_account_view_title() {
        let titles = [
            ("sign", "Sign Message"),
            ("signTypedData", "Sign Data"),
            ("signErc20Permit", "Sign Token Permit"),
            ("transaction", "Sign Transaction"),
            ("access", "Account Access"),
            ("addChain", "Add Chain"),
            ("switchChain", "Switch Chain"),
            ("addToken", "Add Token"),
        ];

        for (request_type, expected) in titles {
            assert_eq!(account_view_title(request_type), Some(expected));
        }

        assert_eq!(account_view_title("unknown"), None);
    }
}
