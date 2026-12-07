// Load the compiled native addon directly so this test cannot pass via the JS fallback.
const assert = require('assert')
const path = require('path')

const addonPath = path.resolve(__dirname, '../compiled/main/crypt/frame_crypt_native.node')
const nativeCrypt = require(addonPath)

const expectedString = '5a0737e8cbcfa24dcc118b0ab1e6d98b'
const expectedBufferHex = '3561303733376538636263666132346463633131386230616231653664393862'

const result = nativeCrypt.stringToKey('0x1234')

assert(Buffer.isBuffer(result), 'Rust stringToKey must return a Node.js Buffer')
assert.strictEqual(result.toString(), expectedString, 'The legacy signer fingerprint string must remain stable')
assert.strictEqual(result.toString('hex'), expectedBufferHex, 'The legacy Buffer bytes must remain stable')

const unicodeResult = nativeCrypt.stringToKey('Perla 🌈')
assert.strictEqual(unicodeResult.toString(), '233adf1157f51f76ecf02f72ce50c246')

console.log('[frame-rust] Native signer fingerprint compatibility checks passed.')
