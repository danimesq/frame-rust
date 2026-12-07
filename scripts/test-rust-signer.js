// Load the native signer addon directly so this test cannot pass via the JS fallback.
const assert = require('assert')
const path = require('path')

const addonPath = path.resolve(
  __dirname,
  '../compiled/resources/domain/signer/frame_signer_native.node'
)
const nativeSigner = require(addonPath)

for (const signerType of ['ring', 'seed', 'trezor', 'ledger', 'lattice']) {
  assert.strictEqual(nativeSigner.getSignerType(signerType), signerType)
}

for (const signerType of ['Ring', 'LEDGER', 'unknown', '']) {
  assert.strictEqual(nativeSigner.getSignerType(signerType) ?? null, null)
}

assert.strictEqual(nativeSigner.isHotSigner('ring'), true)
assert.strictEqual(nativeSigner.isHotSigner('seed'), true)
assert.strictEqual(nativeSigner.isHotSigner('ledger'), false)

for (const signerType of ['ledger', 'trezor', 'lattice']) {
  assert.strictEqual(nativeSigner.isHardwareSigner(signerType), true, signerType)
}

for (const signerType of ['ring', 'seed', 'unknown', '']) {
  assert.strictEqual(nativeSigner.isHardwareSigner(signerType), false, signerType)
}

assert.strictEqual(nativeSigner.isSignerReady('ok'), true)
assert.strictEqual(nativeSigner.isSignerReady('OK'), false)
assert.strictEqual(nativeSigner.isSignerReady('disconnected'), false)

const signerTypes = ['ledger', 'ledger', 'trezor', 'seed', 'LEDGER', 'ledger']
const signerStatuses = ['ok', 'disconnected', 'error', 'error', 'error', 'OK']

assert.deepStrictEqual(
  nativeSigner.findUnavailableSignerIndices('ledger', 'ledger', signerTypes, signerStatuses),
  [1, 5]
)
assert.deepStrictEqual(
  nativeSigner.findUnavailableSignerIndices('LEDGER', 'ledger', signerTypes, signerStatuses),
  [4]
)
assert.deepStrictEqual(
  nativeSigner.findUnavailableSignerIndices('seed', 'seed', ['seed'], ['error']),
  []
)

console.log('[frame-rust] Native signer-domain compatibility checks passed.')
