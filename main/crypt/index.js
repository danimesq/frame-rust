const crypto = require('crypto')

// Native N-API implementation is built into compiled/main/crypt during compile.
// Keep the JS implementation as a compatibility fallback so Electron remains
// runnable on developer machines that do not have the Rust toolchain installed.
let rustCrypt
try {
  rustCrypt = require('./frame_crypt_native.node')
} catch (error) {
  // Missing or unloadable native addons fall back safely. Unexpected module
  // initialization errors should still surface instead of being hidden.
  if (!['MODULE_NOT_FOUND', 'ERR_DLOPEN_FAILED'].includes(error.code)) {
    throw error
  }
}

const legacyStringToKey = (pass) => {
  const hash = crypto.createHash('sha256').update(pass)
  return Buffer.from(hash.digest('hex').substring(0, 32))
}

const stringToKey = (pass) => {
  // The existing call site passes addresses.join(), a UTF-8 string. Preserve
  // Node crypto's wider input support for any other existing callers.
  if (rustCrypt && typeof pass === 'string') {
    return rustCrypt.stringToKey(pass)
  }

  return legacyStringToKey(pass)
}

module.exports = { stringToKey }
