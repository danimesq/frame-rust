const { stringToKey } = require('../../../main/crypt')

describe('main/crypt stringToKey compatibility', () => {
  it('preserves the existing signer fingerprint bytes for strings', () => {
    const result = stringToKey('0x1234')

    expect(Buffer.isBuffer(result)).toBe(true)
    expect(result.toString()).toBe('5a0737e8cbcfa24dcc118b0ab1e6d98b')
    expect(result.toString('hex')).toBe('3561303733376538636263666132346463633131386230616231653664393862')
  })

  it('preserves Node crypto input support for Buffer values', () => {
    const result = stringToKey(Buffer.from('0x1234'))

    expect(Buffer.isBuffer(result)).toBe(true)
    expect(result.toString()).toBe('5a0737e8cbcfa24dcc118b0ab1e6d98b')
  })
})
