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


// 6. Fee-history calculations (default, OP Stack-compatible average, Polygon floor).
const gasBlocks = [
  {
    baseFee: 8,
    gasUsedRatio: 0.18,
    rewards: [1000000000],
    rewardSortKeys: ['1000000000']
  },
  {
    baseFee: 8,
    gasUsedRatio: 0.23,
    rewards: [2000000000],
    rewardSortKeys: ['2000000000']
  },
  {
    baseFee: 8,
    gasUsedRatio: 0.17,
    rewards: [1000000000],
    rewardSortKeys: ['1000000000']
  },
  { baseFee: 182, rewards: [], rewardSortKeys: [] }
]
const estimatedFees = nativeDomain.calculateGasFees(gasBlocks, 0, 'median', null)
assert.strictEqual(estimatedFees.nextBaseFee, 182)
assert.strictEqual(estimatedFees.maxBaseFeePerGas, 231)
assert.strictEqual(estimatedFees.maxPriorityFeePerGas, 1000000000)
assert.strictEqual(estimatedFees.maxFeePerGas, 1231000000)
const polygonFees = nativeDomain.calculateGasFees(gasBlocks, 0, 'median', 30000000000)
assert.strictEqual(polygonFees.maxPriorityFeePerGas, 30000000000)
const averageFees = nativeDomain.calculateGasFees(gasBlocks, 0, 'average', null)
assert.strictEqual(averageFees.maxPriorityFeePerGas, 1333333333)

const lexicalMedianBlocks = [
  { baseFee: 1, gasUsedRatio: 0.5, rewards: [2], rewardSortKeys: ['2'] },
  { baseFee: 1, gasUsedRatio: 0.5, rewards: [150], rewardSortKeys: ['150'] },
  { baseFee: 1, gasUsedRatio: 0.5, rewards: [1e21], rewardSortKeys: [String(1e21)] },
  { baseFee: 9, rewards: [], rewardSortKeys: [] }
]
const lexicalMedianFees = nativeDomain.calculateGasFees(lexicalMedianBlocks, 0, 'median', null)
assert.strictEqual(lexicalMedianBlocks[2].rewardSortKeys[0], '1e+21')
assert.strictEqual(lexicalMedianFees.maxPriorityFeePerGas, 1e21)

// 7. Transaction classification, signer compatibility, and fee policy.
assert.strictEqual(nativeDomain.classifyTransaction(false, 10, '0x1234', 'unknown'), 0)
assert.strictEqual(nativeDomain.classifyTransaction(true, 4, '0x12', 'external'), 1)
assert.strictEqual(nativeDomain.classifyTransaction(true, 4, '0x12', 'contract'), 2)
assert.strictEqual(nativeDomain.classifyTransaction(true, 2, '0x', 'external'), 3)
assert.strictEqual(nativeDomain.maxFeeForChain('0x1'), 2e18)
assert.strictEqual(nativeDomain.maxFeeForChain('250'), 250e18)
assert.strictEqual(nativeDomain.maxFeeForChain('999'), 50e18)
assert.strictEqual(nativeDomain.feeTotalOverMax(true, '0x10', '', '0x10', 255), true)
assert.strictEqual(nativeDomain.feeTotalOverMax(false, '', '0x10', '0x10', 256), false)
assert.strictEqual(nativeDomain.isLondonTransaction('0x2'), true)
assert.strictEqual(nativeDomain.isLondonTransaction('0x02'), false)
assert.strictEqual(nativeDomain.signerSupportsLondon('ledger', 1, 8, 9, ''), false)
assert.strictEqual(nativeDomain.signerSupportsLondon('ledger', 1, 9, 0, ''), true)
assert.strictEqual(nativeDomain.signerSupportsLondon('trezor', 1, 10, 4, 'trezor one'), true)
assert.strictEqual(nativeDomain.signerSupportsLondon('trezor', 2, 4, 2, 'trezor t'), true)
assert.strictEqual(nativeDomain.signerSupportsLondon('unknown', 9, 9, 9, ''), false)

// 8. BigNumber-compatible integer addition and EIP-2612 Permit recognition.
assert.strictEqual(nativeDomain.addFeeValuesAsHex('0x1a', '0x2'), '1c')
assert.strictEqual(
  nativeDomain.addFeeValuesAsHex('9007199254740993', '9007199254740993'),
  '40000000000002'
)
const permitProperties = [
  ['owner', 'address'],
  ['spender', 'address'],
  ['value', 'uint256'],
  ['nonce', 'uint256'],
  ['deadline', 'uint256']
]
assert.strictEqual(
  nativeDomain.identifiesEip2612Permit(
    permitProperties,
    ['owner', 'spender', 'value', 'nonce', 'deadline'],
    ['chainId', 'verifyingContract']
  ),
  true
)
assert.strictEqual(
  nativeDomain.identifiesEip2612Permit(
    permitProperties.slice(0, 4),
    ['owner', 'spender', 'value', 'nonce', 'deadline'],
    ['chainId', 'verifyingContract']
  ),
  false
)

console.log('[frame-rust] Domain, gas, and transaction native migration checks passed.')
