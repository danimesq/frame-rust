export interface FrameDomainNative {
  accountHasAddress: (lowercaseId: string, lowercaseAddress: string) => boolean
  accountSort: (aCreated: string, bCreated: string) => number
  compareBalanceSort: (
    aTotalValue: string,
    bTotalValue: string,
    aBalance: string,
    bBalance: string
  ) => number
  isNativeCurrency: (address: string, nativeCurrency: string) => boolean
  makeTokenId: (chainId: string, lowercaseAddress: string) => string
  typeSupportsBaseFee: (transactionType: string) => boolean
  isNetworkConnected: (primaryConnected: boolean, secondaryConnected: boolean) => boolean
  isNetworkEnabled: (enabled: boolean) => boolean
  chainUsesOptimismFees: (chainId: number) => boolean
  matchFilter: (filter: string, properties: string[]) => boolean
  isNonZeroHex: (value: string) => boolean
}

// All five migrations share one addon. It sits beside this module in the
// compiled Electron tree; the second path also supports source-based tooling.
function loadFrameDomainNative(): FrameDomainNative | undefined {
  const candidates = [
    './frame_domain_native.node',
    '../../compiled/resources/domain/frame_domain_native.node'
  ]

  for (const candidate of candidates) {
    try {
      return require(candidate) as FrameDomainNative
    } catch (error: any) {
      if (!['MODULE_NOT_FOUND', 'ERR_DLOPEN_FAILED'].includes(error?.code)) {
        throw error
      }
    }
  }

  return undefined
}

export const frameDomainNative = loadFrameDomainNative()
