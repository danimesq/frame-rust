// Load the shared native addon directly so checks cannot pass via JS fallbacks.
const assert = require('assert')
const path = require('path')

const addonPath = path.resolve(
  __dirname,
  '../compiled/resources/domain/frame_domain_native.node'
)
const nativeDomain = require(addonPath)

// 1. Account matching and creation ordering.
assert.strictEqual(nativeDomain.accountHasAddress('0xabc', '0xabc'), true)
assert.strictEqual(nativeDomain.accountHasAddress('0xabc', '0xdef'), false)
assert.strictEqual(nativeDomain.accountSort('new:20', '10:999'), -1)
assert.strictEqual(nativeDomain.accountSort('10:20', 'new:1'), 1)
assert.strictEqual(Number.isNaN(nativeDomain.accountSort('new:invalid', 'new:bad')), true)
assert.strictEqual(nativeDomain.accountSort('0x10:1', '0xf:1'), -1)

// 2. Balance ordering, native currency matching and token IDs.
assert.strictEqual(
  nativeDomain.compareBalanceSort('9007199254740992', '9007199254740993', '1', '1'),
  1
)
assert.strictEqual(
  nativeDomain.compareBalanceSort('5', '5', '1.000000000000000001', '1.000000000000000002'),
  1
)
assert.strictEqual(
  nativeDomain.isNativeCurrency(
    '0x0000000000000000000000000000000000000000',
    '0x0000000000000000000000000000000000000000'
  ),
  true
)
assert.strictEqual(nativeDomain.isNativeCurrency('0xABC', '0xabc'), false)
assert.strictEqual(nativeDomain.makeTokenId('10', '0xabcd'), '10:0xabcd')

// 3. EIP-1559 transaction type classification.
for (const value of ['0x2', '2', '2extra', '02', '0X2']) {
  assert.strictEqual(nativeDomain.typeSupportsBaseFee(value), true, value)
}
for (const value of ['', '0x0', '0x1', '3', '0b10']) {
  assert.strictEqual(nativeDomain.typeSupportsBaseFee(value), false, value)
}

// 4. Network connection and fee policy.
assert.strictEqual(nativeDomain.isNetworkConnected(true, false), true)
assert.strictEqual(nativeDomain.isNetworkConnected(false, true), true)
assert.strictEqual(nativeDomain.isNetworkConnected(false, false), false)
assert.strictEqual(nativeDomain.isNetworkEnabled(true), true)
assert.strictEqual(nativeDomain.isNetworkEnabled(false), false)
for (const chainId of [10, 420, 8453, 84531, 84532, 7777777, 11155420]) {
  assert.strictEqual(nativeDomain.chainUsesOptimismFees(chainId), true, String(chainId))
}
assert.strictEqual(nativeDomain.chainUsesOptimismFees(1), false)

// 5. Utility filtering and non-zero hex detection.
assert.strictEqual(nativeDomain.matchFilter('one two', ['one', 'two']), true)
assert.strictEqual(nativeDomain.matchFilter('one missing', ['one', 'two']), false)
assert.strictEqual(nativeDomain.matchFilter('', []), true)
assert.strictEqual(nativeDomain.isNonZeroHex(''), false)
assert.strictEqual(nativeDomain.isNonZeroHex('0x'), false)
assert.strictEqual(nativeDomain.isNonZeroHex('0x0'), false)
assert.strictEqual(nativeDomain.isNonZeroHex('0x00'), true)
assert.strictEqual(nativeDomain.isNonZeroHex('0X0'), true)

console.log('[frame-rust] Five native domain migration checks passed.')
