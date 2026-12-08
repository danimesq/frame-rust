// Load the native request addon directly so this test cannot pass via the JS fallback.
const assert = require('assert')
const path = require('path')

const addonPath = path.resolve(
  __dirname,
  '../compiled/resources/domain/request/frame_request_native.node'
)
const nativeRequest = require(addonPath)

const nonCancelableStatuses = [
  'sent',
  'sending',
  'verifying',
  'confirming',
  'confirmed',
  'error',
  'declined'
]

for (const status of nonCancelableStatuses) {
  assert.strictEqual(nativeRequest.isCancelableRequest(status), false, status)
}

for (const status of ['', 'pending', 'success', 'Sent', 'cancelled']) {
  assert.strictEqual(nativeRequest.isCancelableRequest(status), true, status)
}

for (const requestType of ['sign', 'signTypedData', 'signErc20Permit']) {
  assert.strictEqual(nativeRequest.isSignatureRequest(requestType), true, requestType)
}

for (const requestType of ['transaction', 'access', 'addChain', 'unknown', 'Sign']) {
  assert.strictEqual(nativeRequest.isSignatureRequest(requestType), false, requestType)
}

assert.strictEqual(nativeRequest.isTransactionRequest('transaction'), true)
assert.strictEqual(nativeRequest.isTransactionRequest('Transaction'), false)

for (const requestType of ['signTypedData', 'signErc20Permit']) {
  assert.strictEqual(nativeRequest.isTypedMessageSignatureRequest(requestType), true, requestType)
}

for (const requestType of ['sign', 'transaction', 'unknown']) {
  assert.strictEqual(nativeRequest.isTypedMessageSignatureRequest(requestType), false, requestType)
}

const expectedTitles = {
  sign: 'Sign Message',
  signTypedData: 'Sign Data',
  signErc20Permit: 'Sign Token Permit',
  transaction: 'Sign Transaction',
  access: 'Account Access',
  addChain: 'Add Chain',
  switchChain: 'Switch Chain',
  addToken: 'Add Token'
}

for (const [requestType, title] of Object.entries(expectedTitles)) {
  assert.strictEqual(nativeRequest.accountViewTitle(requestType), title, requestType)
}

// N-API maps Rust Option::None to JavaScript null on the raw native boundary.
assert.strictEqual(nativeRequest.accountViewTitle('unknown'), null)

console.log('[frame-rust] Native request-domain compatibility checks passed.')
