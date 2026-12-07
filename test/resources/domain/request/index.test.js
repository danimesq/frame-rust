import {
  accountViewTitles,
  getSignatureRequestClass,
  isCancelableRequest,
  isSignatureRequest,
  isTransactionRequest,
  isTypedMessageSignatureRequest
} from '../../../../resources/domain/request'
import type { AccountRequest, RequestType } from '../../../../main/accounts/types'

describe('#isCancelableRequest', () => {
  it.each(['sent', 'sending', 'verifying', 'confirming', 'confirmed', 'error', 'declined'])(
    'does not allow cancellation for %s requests',
    (status) => {
      expect(isCancelableRequest(status)).toBe(false)
    }
  )

  it.each(['', 'pending', 'success', 'Sent', 'cancelled'])('allows cancellation for %s', (status) => {
    expect(isCancelableRequest(status)).toBe(true)
  })
})

describe('#getSignatureRequestClass', () => {
  it('preserves the existing status class formatting', () => {
    expect(getSignatureRequestClass({ status: 'pending' })).toBe('signerRequest Pending')
    expect(getSignatureRequestClass({ status: 'SENDING' })).toBe('signerRequest Sending')
    expect(getSignatureRequestClass({})).toBe('signerRequest ')
  })

  it('keeps JavaScript Unicode casing behavior', () => {
    expect(getSignatureRequestClass({ status: 'ßETA' })).toBe('signerRequest SSeta')
  })
})

describe('request type guards', () => {
  const request = (type: RequestType) => ({ type } as AccountRequest)

  it.each(['sign', 'signTypedData', 'signErc20Permit'] as RequestType[])(
    'recognizes %s as a signature request',
    (type) => {
      expect(isSignatureRequest(request(type))).toBe(true)
    }
  )

  it('does not misclassify transactions as signature requests', () => {
    expect(isSignatureRequest(request('transaction'))).toBe(false)
  })

  it('recognizes only transaction requests', () => {
    expect(isTransactionRequest(request('transaction'))).toBe(true)
    expect(isTransactionRequest(request('sign'))).toBe(false)
  })

  it.each(['signTypedData', 'signErc20Permit'] as RequestType[])(
    'recognizes %s as a typed-message signature request',
    (type) => {
      expect(isTypedMessageSignatureRequest(request(type))).toBe(true)
    }
  )

  it('does not classify a plain signature as typed data', () => {
    expect(isTypedMessageSignatureRequest(request('sign'))).toBe(false)
  })
})

describe('#accountViewTitles', () => {
  it('preserves every account request title', () => {
    expect(accountViewTitles).toStrictEqual({
      sign: 'Sign Message',
      signTypedData: 'Sign Data',
      signErc20Permit: 'Sign Token Permit',
      transaction: 'Sign Transaction',
      access: 'Account Access',
      addChain: 'Add Chain',
      switchChain: 'Switch Chain',
      addToken: 'Add Token'
    })
  })
})
