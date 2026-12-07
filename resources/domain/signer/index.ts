import type Signer from '../../../main/signers/Signer'

// in order of increasing priority
export enum Type {
  Ring = 'ring',
  Seed = 'seed',
  Trezor = 'trezor',
  Ledger = 'ledger',
  Lattice = 'lattice'
}

interface SignerNative {
  getSignerType: (typeValue: string) => string | null | undefined
  isHotSigner: (lowercaseType: string) => boolean
  isHardwareSigner: (lowercaseType: string) => boolean
  isSignerReady: (status: string) => boolean
  findUnavailableSignerIndices: (
    requestedType: string,
    lowercaseRequestedType: string,
    signerTypes: string[],
    signerStatuses: string[]
  ) => number[]
}

// Keep the public TypeScript API intact and use the Rust addon when it exists.
// The original implementation remains the fallback for local JS-only setups.
function loadRustSigner(): SignerNative | undefined {
  const candidates = [
    './frame_signer_native.node',
    '../../../compiled/resources/domain/signer/frame_signer_native.node'
  ]

  for (const candidate of candidates) {
    try {
      return require(candidate) as SignerNative
    } catch (error: any) {
      // Missing or unloadable native addons must not prevent Frame from starting.
      if (!['MODULE_NOT_FOUND', 'ERR_DLOPEN_FAILED'].includes(error?.code)) {
        throw error
      }
    }
  }

  return undefined
}

const rustSigner = loadRustSigner()

function signerTypeOf(typeOrSigner: string | Signer): string {
  return typeof typeOrSigner === 'string' ? typeOrSigner : typeOrSigner.type
}

export function getSignerType(typeValue: string) {
  if (rustSigner) {
    try {
      return (rustSigner.getSignerType(typeValue) ?? undefined) as Type | undefined
    } catch {
      // Fall through to the historical TypeScript implementation.
    }
  }

  return Object.values(Type).find((type) => type === typeValue)
}

export function getSignerDisplayType(typeOrSigner: string | Signer = '') {
  const signerType = signerTypeOf(typeOrSigner)
  const lowercaseType = signerType.toLowerCase()
  const isHot = rustSigner
    ? rustSigner.isHotSigner(lowercaseType)
    : ['ring', 'seed'].includes(lowercaseType)

  return isHot ? 'hot' : signerType
}

export function isHardwareSigner(typeOrSigner: string | Signer = '') {
  const signerType = signerTypeOf(typeOrSigner)
  const lowercaseType = signerType.toLowerCase()

  return rustSigner
    ? rustSigner.isHardwareSigner(lowercaseType)
    : ['ledger', 'trezor', 'lattice'].includes(lowercaseType)
}

export function isSignerReady(signer: Signer) {
  return rustSigner ? rustSigner.isSignerReady(signer.status) : signer.status === 'ok'
}

export function findUnavailableSigners(signerTypeValue: string, signers: Signer[]): Signer[] {
  const lowercaseRequestedType = signerTypeValue.toLowerCase()

  if (rustSigner) {
    try {
      const indices = rustSigner.findUnavailableSignerIndices(
        signerTypeValue,
        lowercaseRequestedType,
        signers.map((signer) => signer.type),
        signers.map((signer) => signer.status)
      )

      // Return the original signer instances, not deserialized copies.
      return indices.map((index) => signers[index])
    } catch {
      // Preserve the legacy path if the addon cannot handle an unexpected input.
    }
  }

  if (!['ledger', 'trezor', 'lattice'].includes(lowercaseRequestedType)) return []

  return signers.filter((signer) => signer.type === signerTypeValue && signer.status !== 'ok')
}
