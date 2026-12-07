use napi::bindgen_prelude::Buffer;
use napi_derive::napi;
use sha2::{Digest, Sha256};

// Preserve the historical JavaScript behavior exactly.
//
// The old implementation took the first 32 hexadecimal characters of the
// SHA-256 digest and then called Buffer.from(string) without an encoding.
// That creates 32 UTF-8/ASCII bytes, not the original 16 digest bytes.
// Existing signer IDs depend on this representation, so do not "correct" it.
fn legacy_string_to_key_bytes(pass: &str) -> Vec<u8> {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    let digest = Sha256::digest(pass.as_bytes());
    let mut output = Vec::with_capacity(32);

    for byte in digest.iter().take(16) {
        let value = *byte;
        output.push(HEX[(value >> 4) as usize]);
        output.push(HEX[(value & 0x0f) as usize]);
    }

    output
}

/// Derive the legacy deterministic signer identifier bytes.
///
/// This is a compatibility fingerprint for the existing signer store. It is
/// not a password KDF and must not be reused to protect secrets.
#[napi(js_name = "stringToKey")]
pub fn string_to_key(pass: String) -> Buffer {
    legacy_string_to_key_bytes(&pass).into()
}

#[cfg(test)]
mod tests {
    use super::legacy_string_to_key_bytes;

    #[test]
    fn preserves_existing_signer_fingerprint_format() {
        let expected: &[u8] = b"5a0737e8cbcfa24dcc118b0ab1e6d98b";
        assert_eq!(legacy_string_to_key_bytes("0x1234").as_slice(), expected);
    }

    #[test]
    fn preserves_utf8_input_behavior() {
        let expected: &[u8] = b"233adf1157f51f76ecf02f72ce50c246";
        assert_eq!(legacy_string_to_key_bytes("Perla 🌈").as_slice(), expected);
    }

    #[test]
    fn preserves_empty_input_behavior() {
        let expected: &[u8] = b"e3b0c44298fc1c149afbf4c8996fb924";
        assert_eq!(legacy_string_to_key_bytes("").as_slice(), expected);
    }
}
