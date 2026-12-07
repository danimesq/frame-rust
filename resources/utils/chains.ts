import { utils } from 'ethers'
import { hexToInt } from '.'
import { frameDomainNative } from '../domain/native'

import type { Chain } from '../../main/store/state'

export function isNetworkConnected(network: Chain) {
  const primaryConnected =
    network && network.connection.primary && network.connection.primary.connected
  const secondaryConnected =
    network && network.connection.secondary && network.connection.secondary.connected

  // Use the native path only when both values have the expected boolean shape.
  if (
    frameDomainNative &&
    typeof primaryConnected === 'boolean' &&
    typeof secondaryConnected === 'boolean'
  ) {
    return frameDomainNative.isNetworkConnected(primaryConnected, secondaryConnected)
  }

  return (
    network &&
    ((network.connection.primary && network.connection.primary.connected) ||
      (network.connection.secondary && network.connection.secondary.connected))
  )
}

export function isNetworkEnabled(network: Chain) {
  return frameDomainNative && typeof network.on === 'boolean'
    ? frameDomainNative.isNetworkEnabled(network.on)
    : network.on
}

export function chainUsesOptimismFees(chainId: number) {
  return frameDomainNative
    ? frameDomainNative.chainUsesOptimismFees(chainId)
    : [10, 420, 8453, 84531, 84532, 7777777, 11155420].includes(chainId)
}
