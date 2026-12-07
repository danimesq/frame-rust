import FrameAccount from '../../../main/accounts/Account'
import { getSignerDisplayType } from '../signer'
import { frameDomainNative } from '../native'

export const accountNS = '114c39e5-cd7d-416f-ab9e-5ab6ab0218ce'

export function hasAddress(account: FrameAccount, address = '') {
  const lowercaseId = account.id.toLowerCase()
  const lowercaseAddress = address.toLowerCase()

  return frameDomainNative
    ? frameDomainNative.accountHasAddress(lowercaseId, lowercaseAddress)
    : lowercaseId === lowercaseAddress
}

export const isDefaultAccountName = ({ name, lastSignerType }: Account) =>
  name.toLowerCase() === getDefaultAccountName(lastSignerType)

export const getDefaultAccountName = (type: string) => `${getSignerDisplayType(type)} account`

export function accountSort(a: Account, b: Account) {
  if (
    frameDomainNative &&
    typeof a.created === 'string' &&
    typeof b.created === 'string'
  ) {
    return frameDomainNative.accountSort(a.created, b.created)
  }

  try {
    const [aBlockStr, aLocalStr] = a.created.split(':')
    const [bBlockStr, bLocalStr] = b.created.split(':')

    const aLocal = parseInt(aLocalStr)
    const bLocal = parseInt(bLocalStr)

    if (aBlockStr === 'new' && bBlockStr !== 'new') return -1
    if (bBlockStr !== 'new' && aBlockStr === 'new') return 1
    if (aBlockStr === 'new' && bBlockStr === 'new') return bLocal - aLocal

    const aBlock = parseInt(aBlockStr)
    const bBlock = parseInt(bBlockStr)

    return bBlock - aBlock
  } catch (e) {
    console.error(e)
    return 0
  }
}
