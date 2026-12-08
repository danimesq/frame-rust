// Verify every Ledger transport's resolved node-hid native binding inside Electron.
// This smoke test enumerates devices but never opens one or sends a command.
const assert = require('assert')
const path = require('path')

const transportPackages = [
  '@ledgerhq/device-transport-kit-node-hid',
  '@ledgerhq/hw-transport-node-hid-noevents',
  '@ledgerhq/hw-transport-node-hid-singleton'
]

function resolveNodeHidPackages() {
  const installedTransports = []

  for (const name of transportPackages) {
    try {
      installedTransports.push({
        name,
        entry: require.resolve(name)
      })
    } catch {
      // A transport can be absent while the migration is in progress.
    }
  }

  const resolved = new Map()

  for (const transport of installedTransports) {
    const entry = require.resolve('node-hid', {
      paths: [path.dirname(transport.entry)]
    })
    const existing = resolved.get(entry)

    if (existing) {
      existing.transports.push(transport.name)
    } else {
      resolved.set(entry, {
        entry,
        transports: [transport.name]
      })
    }
  }

  // Keep the test useful if Frame later switches transports or uses node-hid directly.
  if (resolved.size === 0) {
    const entry = require.resolve('node-hid', { paths: [process.cwd()] })
    resolved.set(entry, {
      entry,
      transports: ['root dependency']
    })
  }

  return [...resolved.values()]
}

async function inspectNodeHid(candidate) {
  const packageRoot = path.dirname(candidate.entry)
  const nodeHidPackage = require(path.join(packageRoot, 'package.json'))
  const HID = require(candidate.entry)
  const runtimeNapi = Number(process.versions.napi)
  const addonNapiVersions = nodeHidPackage.binary && nodeHidPackage.binary.napi_versions

  assert(
    Number.isInteger(runtimeNapi) && runtimeNapi > 0,
    'Electron did not expose a valid Node-API version'
  )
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

  // node-hid v2 exposes devices(); v3 also exposes devicesAsync().
  // Calling the enumeration API forces the native addon to load without requiring hardware.
  let devices
  if (typeof HID.devicesAsync === 'function') {
    devices = await HID.devicesAsync()
  } else if (typeof HID.devices === 'function') {
    devices = HID.devices()
  }

  assert(Array.isArray(devices), 'node-hid did not return a HID device list')

  return {
    transports: candidate.transports,
    version: nodeHidPackage.version,
    addonNodeApi: addonNapiVersions,
    nativeEntry: candidate.entry,
    enumeratedDevices: devices.length
  }
}

async function main() {
  if (!process.versions.electron) {
    throw new Error('Run this check inside Electron with ELECTRON_RUN_AS_NODE=1.')
  }

  const results = []
  for (const candidate of resolveNodeHidPackages()) {
    results.push(await inspectNodeHid(candidate))
  }

  console.log(
    JSON.stringify(
      {
        electron: process.versions.electron,
        node: process.versions.node,
        nodeApi: Number(process.versions.napi),
        nodeHidBindings: results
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
