import { isHardwareSigner } from '../../../../resources/domain/signer'

describe('#isHardwareSigner', () => {
  const hardwareSigners = ['lattice', 'trezor', 'ledger']

  hardwareSigners.forEach((signerType) => {
    it(`considers a string type of ${signerType} to be a hardware signer`, () => {
      expect(isHardwareSigner(signerType)).toBe(true)
    })
  })

  it('determines the hardware type of a signer object', () => {
    const signer = { type: 'ledger' }
    expect(isHardwareSigner(signer)).toBe(true)
  })

  it('handles signer types regardless of case', () => {
    expect(isHardwareSigner('tReZoR')).toBe(true)
  })

  it('does not consider an unexpected type to be a hardware signer', () => {
    expect(isHardwareSigner('seed')).toBe(false)
  })
})


import {
  findUnavailableSigners,
  getSignerDisplayType,
  getSignerType,
  isSignerReady,
  Type
} from '../../../../resources/domain/signer'

const signer = (type, status) => ({ type, status })

describe('#getSignerType', () => {
  it.each([
    ['ring', Type.Ring],
    ['seed', Type.Seed],
    ['trezor', Type.Trezor],
    ['ledger', Type.Ledger],
    ['lattice', Type.Lattice]
  ])('resolves the exact signer type %s', (value, expected) => {
    expect(getSignerType(value)).toBe(expected)
  })

  it.each(['Ring', 'LEDGER', 'unknown', ''])('does not normalize unknown type %s', (value) => {
    expect(getSignerType(value)).toBeUndefined()
  })
})

describe('#getSignerDisplayType', () => {
  it('groups Ring and Seed signers under the hot display type', () => {
    expect(getSignerDisplayType('ring')).toBe('hot')
    expect(getSignerDisplayType('seed')).toBe('hot')
    expect(getSignerDisplayType('rInG')).toBe('hot')
    expect(getSignerDisplayType(signer('SEED', 'ok'))).toBe('hot')
  })

  it('preserves the original type for hardware and unknown signers', () => {
    expect(getSignerDisplayType('ledger')).toBe('ledger')
    expect(getSignerDisplayType(signer('Trezor', 'ok'))).toBe('Trezor')
    expect(getSignerDisplayType('custom')).toBe('custom')
    expect(getSignerDisplayType()).toBe('')
  })
})

describe('#isSignerReady', () => {
  it('requires the exact ok status', () => {
    expect(isSignerReady(signer('ledger', 'ok'))).toBe(true)
    expect(isSignerReady(signer('ledger', 'OK'))).toBe(false)
    expect(isSignerReady(signer('ledger', 'disconnected'))).toBe(false)
  })
})

describe('#findUnavailableSigners', () => {
  const signers = [
    signer('ledger', 'ok'),
    signer('ledger', 'disconnected'),
    signer('trezor', 'error'),
    signer('seed', 'error'),
    signer('LEDGER', 'error'),
    signer('ledger', 'OK')
  ]

  it('returns only unavailable signers of the exact requested hardware type', () => {
    expect(findUnavailableSigners('ledger', signers)).toStrictEqual([signers[1], signers[5]])
    expect(findUnavailableSigners('trezor', signers)).toStrictEqual([signers[2]])
  })

  it('keeps hardware detection case-insensitive but filtering case-sensitive', () => {
    expect(findUnavailableSigners('LEDGER', signers)).toStrictEqual([signers[4]])
  })

  it('does not return hot or unknown signer types', () => {
    expect(findUnavailableSigners('seed', signers)).toStrictEqual([])
    expect(findUnavailableSigners('custom', signers)).toStrictEqual([])
  })

  it('returns an empty array when no signers are supplied', () => {
    expect(findUnavailableSigners('ledger', [])).toStrictEqual([])
  })
})
