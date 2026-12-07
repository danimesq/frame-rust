import type {
  AccountRequest,
  RequestType,
  SignatureRequest,
  SignTypedDataRequest,
  TransactionRequest
} from '../../../main/accounts/types'
import { capitalize } from '../../utils'

interface RequestNative {
  isCancelableRequest: (status: string) => boolean
  isSignatureRequest: (requestType: string) => boolean
  isTransactionRequest: (requestType: string) => boolean
  isTypedMessageSignatureRequest: (requestType: string) => boolean
  accountViewTitle: (requestType: string) => string | undefined
}

// Prefer the Rust addon in Electron builds, but keep the TypeScript module
// usable in development environments where native binaries are unavailable.
function loadRustRequest(): RequestNative | undefined {
  const candidates = [
    './frame_request_native.node',
    '../../../compiled/resources/domain/request/frame_request_native.node'
  ]

  for (const candidate of candidates) {
    try {
      return require(candidate) as RequestNative
    } catch (error: any) {
      // A missing addon or an incompatible native binary must not stop Frame
      // from starting. Unexpected initialization errors should remain visible.
      if (!['MODULE_NOT_FOUND', 'ERR_DLOPEN_FAILED'].includes(error?.code)) {
        throw error
      }
    }
  }

  return undefined
}

const rustRequest = loadRustRequest()

const nonCancelableStatuses = [
  'sent',
  'sending',
  'verifying',
  'confirming',
  'confirmed',
  'error',
  'declined'
]

export const isCancelableRequest = (status: string): boolean =>
  rustRequest
    ? rustRequest.isCancelableRequest(status)
    : !nonCancelableStatuses.includes(status)

// Keep presentation casing in JavaScript to preserve its exact Unicode
// capitalization behavior. This function is intentionally not part of the
// Rust domain boundary.
export const getSignatureRequestClass = ({ status = '' }) => `signerRequest ${capitalize(status)}`

export const isSignatureRequest = (request: AccountRequest): request is SignatureRequest =>
  rustRequest
    ? rustRequest.isSignatureRequest(request.type)
    : ['sign', 'signTypedData', 'signErc20Permit'].includes(request.type)

export const isTransactionRequest = (request: AccountRequest): request is TransactionRequest =>
  rustRequest
    ? rustRequest.isTransactionRequest(request.type)
    : request.type === 'transaction'

export const isTypedMessageSignatureRequest = (
  request: AccountRequest
): request is SignTypedDataRequest =>
  rustRequest
    ? rustRequest.isTypedMessageSignatureRequest(request.type)
    : ['signTypedData', 'signErc20Permit'].includes(request.type)

const legacyAccountViewTitles: Record<RequestType, string> = {
  sign: 'Sign Message',
  signTypedData: 'Sign Data',
  signErc20Permit: 'Sign Token Permit',
  transaction: 'Sign Transaction',
  access: 'Account Access',
  addChain: 'Add Chain',
  switchChain: 'Switch Chain',
  addToken: 'Add Token'
}

// Preserve the exported object and insertion order while sourcing its values
// from Rust whenever the native module is present.
export const accountViewTitles = Object.keys(legacyAccountViewTitles).reduce(
  (titles, requestType) => {
    const typedRequest = requestType as RequestType
    titles[typedRequest] =
      rustRequest?.accountViewTitle(typedRequest) ?? legacyAccountViewTitles[typedRequest]
    return titles
  },
  {} as Record<RequestType, string>
)
