/// Signer types supported by Frame, ordered by increasing priority.
pub fn get_signer_type(type_value: &str) -> Option<&'static str> {
    match type_value {
        "ring" => Some("ring"),
        "seed" => Some("seed"),
        "trezor" => Some("trezor"),
        "ledger" => Some("ledger"),
        "lattice" => Some("lattice"),
        _ => None,
    }
}

/// Check a signer type that has already been lowercased by the JS boundary.
///
/// JavaScript's Unicode-aware `toLowerCase` remains at the boundary so this
/// crate only needs to compare the resulting canonical ASCII signer names.
pub fn is_hot_signer(lowercase_type: &str) -> bool {
    matches!(lowercase_type, "ring" | "seed")
}

/// Check whether a lowercased signer type belongs to a hardware wallet.
pub fn is_hardware_signer(lowercase_type: &str) -> bool {
    matches!(lowercase_type, "ledger" | "trezor" | "lattice")
}

/// A signer is ready only when its status is exactly `ok`.
pub fn is_signer_ready(status: &str) -> bool {
    status == "ok"
}

/// Return indices of unavailable signers matching the exact requested type.
///
/// The type is lowercased separately for the hardware classification check,
/// matching the original TypeScript behavior. The subsequent equality check
/// remains case-sensitive. Indices let the JS adapter return the original
/// Signer instances without serializing or cloning device objects.
pub fn find_unavailable_signer_indices(
    requested_type: &str,
    lowercased_requested_type: &str,
    signer_types: &[String],
    signer_statuses: &[String],
) -> Vec<u32> {
    if !is_hardware_signer(lowercased_requested_type) {
        return Vec::new();
    }

    signer_types
        .iter()
        .zip(signer_statuses.iter())
        .enumerate()
        .filter_map(|(index, (signer_type, status))| {
            if signer_type.as_str() == requested_type && !is_signer_ready(status) {
                u32::try_from(index).ok()
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        find_unavailable_signer_indices, get_signer_type, is_hardware_signer, is_hot_signer,
        is_signer_ready,
    };

    #[test]
    fn resolves_only_the_five_exact_signer_types() {
        let types = ["ring", "seed", "trezor", "ledger", "lattice"];

        for signer_type in types {
            assert_eq!(get_signer_type(signer_type), Some(signer_type));
        }

        for signer_type in ["Ring", "LEDGER", "unknown", ""] {
            assert_eq!(get_signer_type(signer_type), None);
        }
    }

    #[test]
    fn classifies_hot_signers_after_boundary_normalization() {
        assert!(is_hot_signer("ring"));
        assert!(is_hot_signer("seed"));

        for signer_type in ["ledger", "trezor", "lattice", "Ring", "unknown", ""] {
            assert!(!is_hot_signer(signer_type), "{signer_type}");
        }
    }

    #[test]
    fn classifies_hardware_signers_after_boundary_normalization() {
        for signer_type in ["ledger", "trezor", "lattice"] {
            assert!(is_hardware_signer(signer_type), "{signer_type}");
        }

        for signer_type in ["ring", "seed", "Ledger", "unknown", ""] {
            assert!(!is_hardware_signer(signer_type), "{signer_type}");
        }
    }

    #[test]
    fn requires_the_exact_ready_status() {
        assert!(is_signer_ready("ok"));

        for status in ["", "OK", "ready", "error", "disconnected"] {
            assert!(!is_signer_ready(status), "{status}");
        }
    }

    #[test]
    fn finds_unavailable_signers_without_changing_exact_type_matching() {
        let signer_types = vec![
            "ledger".to_owned(),
            "ledger".to_owned(),
            "trezor".to_owned(),
            "seed".to_owned(),
            "LEDGER".to_owned(),
            "ledger".to_owned(),
        ];
        let signer_statuses = vec![
            "ok".to_owned(),
            "disconnected".to_owned(),
            "error".to_owned(),
            "error".to_owned(),
            "error".to_owned(),
            "OK".to_owned(),
        ];

        assert_eq!(
            find_unavailable_signer_indices("ledger", "ledger", &signer_types, &signer_statuses),
            vec![1, 5]
        );

        assert_eq!(
            find_unavailable_signer_indices("LEDGER", "ledger", &signer_types, &signer_statuses),
            vec![4]
        );
    }

    #[test]
    fn does_not_return_unavailable_hot_signers() {
        let signer_types = vec!["seed".to_owned()];
        let signer_statuses = vec!["error".to_owned()];

        assert!(find_unavailable_signer_indices(
            "seed",
            "seed",
            &signer_types,
            &signer_statuses
        )
        .is_empty());
    }
}
