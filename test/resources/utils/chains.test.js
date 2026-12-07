import {
  chainUsesOptimismFees,
  isNetworkConnected,
  isNetworkEnabled
} from '../../../resources/utils/chains'

describe('#isNetworkConnected', () => {
  it('reports connected if either connection is active', () => {
    expect(isNetworkConnected({ connection: { primary: { connected: true }, secondary: { connected: false } } })).toBe(true)
    expect(isNetworkConnected({ connection: { primary: { connected: false }, secondary: { connected: true } } })).toBe(true)
  })

  it('reports disconnected when both connections are inactive', () => {
    expect(isNetworkConnected({ connection: { primary: { connected: false }, secondary: { connected: false } } })).toBe(false)
  })

  it('preserves the legacy undefined result when both connections are absent', () => {
    expect(isNetworkConnected({ connection: {} })).toBeUndefined()
  })
})

describe('#isNetworkEnabled', () => {
  it('returns the enabled state unchanged', () => {
    expect(isNetworkEnabled({ on: true })).toBe(true)
    expect(isNetworkEnabled({ on: false })).toBe(false)
  })
})

describe('#chainUsesOptimismFees', () => {
  it('recognizes every configured Optimism-family chain id', () => {
    for (const chainId of [10, 420, 8453, 84531, 84532, 7777777, 11155420]) {
      expect(chainUsesOptimismFees(chainId)).toBe(true)
    }
  })

  it('does not classify unrelated chains', () => {
    expect(chainUsesOptimismFees(1)).toBe(false)
    expect(chainUsesOptimismFees(137)).toBe(false)
  })
})
