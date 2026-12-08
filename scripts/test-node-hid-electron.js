// Verify Frame's Ledger transport can load node-hid inside Electron.
// This smoke test enumerates devices but never opens one or sends a command.
const assert = require('assert')
const path = require('path')

function findTransportPackage() {
  // Prefer DMK when installed, but remain useful during the LedgerJS transition.
  const candidates = [
    '@ledgerhq/device-transport-kit-node-hid',
    '@ledgerhq/hw-transport-node-hid-noevents',
    '@ledgerhq/hw-transport-node-hid-singleton'
  ]

  for (const name of candidates) {
    try {
      return { name, entry: require.resolve(name) }
    } catch {
      // This transport package is not part of the current dependency graph.
    }
  }

  return null
}

async function main() {
  if (!process.versions.electron) {
    throw new Error('Run this check inside Electron with ELECTRON_RUN_AS_NODE=1.')
  }

  const transport = findTransportPackage()
  const searchPaths = transport ? [path.dirname(transport.entry)] : [process.cwd()]
  const nodeHidEntry = require.resolve('node-hid', { paths: searchPaths })
  const nodeHidPackage = require(path.join(path.dirname(nodeHidEntry), 'package.json'))
  const HID = require(nodeHidEntry)

  const runtimeNapi = Number(process.versions.napi)
  const addonNapiVersions = nodeHidPackage.binary && nodeHidPackage.binary.napi_versions

  assert(Number.isInteger(runtimeNapi) && runtimeNapi > 0, 'Electron did not expose a valid Node-API version')
  assert(
    Array.isArray(addonNapiVersions) && addonNapiVersions.length > 0,
    'node-hid ' + nodeHidPackage.version + ' does not declare its Node-API prebuild versions'
  )

  for (const version of addonNapiVersions) {
    assert(
      Number(version) <= runtimeNapi,
      'node-hid requires Node-API ' + version + ', but Electron provides Node-API ' + runtimeNapi
    )
  }

  // node-hid v2 exposes devices(); v3 also exposes the asynchronous devicesAsync().
  // Calling the enumeration API forces the native addon to load without requiring hardware.
  let devices
  if (typeof HID.devicesAsync === 'function') {
    devices = await HID.devicesAsync()
  } else if (typeof HID.devices === 'function') {
    devices = HID.devices()
  }

  assert(Array.isArray(devices), 'node-hid did not return a HID device list')

  console.log(
    JSON.stringify(
      {
        electron: process.versions.electron,
        node: process.versions.node,
        nodeApi: runtimeNapi,
        transport: transport ? transport.name : 'root dependency',
        nodeHid: nodeHidPackage.version,
        addonNodeApi: addonNapiVersions,
        enumeratedDevices: devices.length,
        nativeEntry: nodeHidEntry
      },
      null,
      2
    )
  )
}

main().catch((error) => {
  console.error('[node-hid/electron] native loading check failed')
  console.error(error)
  process.exitCode = 1
})
