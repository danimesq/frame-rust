export interface FrameDomainNative {
  calculateGasFees: (
    blocks: Array<{
      baseFee: number
      rewards: number[]
      rewardSortKeys: string[]
      gasUsedRatio?: number
    }>,
    percentileBand: number,
    averageMethod: 'average' | 'median',
    minimumPriorityFeePerGas: number | null
  ) => {
    nextBaseFee: number
    maxBaseFeePerGas: number
    maxPriorityFeePerGas: number
    maxFeePerGas: number
  }
  maxFeeForChain: (chainId: string) => number
  feeTotalOverMax: (
    usesBaseFee: boolean,
    maxFeePerGas: string,
    gasPrice: string,
    gasLimit: string,
    maxTotalFee: number
  ) => boolean
  classifyTransaction: (
    hasTo: boolean,
    dataLength: number,
    data: string,
    recipientType: string
  ) => number
  signerSupportsLondon: (
    signerType: string,
    major: number,
    minor: number,
    patch: number,
    normalizedModel: string
  ) => boolean
  isLondonTransaction: (transactionType: string) => boolean
  addFeeValuesAsHex: (a: string, b: string) => string | null
  identifiesEip2612Permit: (
    properties: string[][],
    messageFields: string[],
    domainFields: string[]
  ) => boolean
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

// The deterministic domain migrations share one addon. It sits beside this
// module in the compiled Electron tree and also supports source-based tooling.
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
