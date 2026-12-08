# 🌈 Node HID compatibility with Electron 45

_Last reviewed: 2026-12-08_

## 🌈 Summary

The repository's current **node-hid 2.1.2** is not known to be ABI-incompatible with Electron 45. Its package metadata declares Node-API (N-API) version 3, and its install script requests an N-API prebuild. Electron 45.6.1 embeds Node.js 24.22.0, whose runtime supports Node-API version 10. Node-API is backward-compatible across later Node.js releases for add-ons built against earlier stable versions.

The README's Electron support table ending at Electron 24 is a published test-coverage range, not a stated maximum. The same README explicitly says future Node/Electron versions should work because node-hid is based on N-API. This makes Electron 45 a validation gap, not proof of a binary ABI break.

Frame now has a native-load smoke test that resolves every distinct node-hid installation used by the installed Ledger transport packages, checks its declared Node-API requirement against Electron's runtime, then calls the HID enumeration API inside Electron. It does not open a device or send commands, so no physical Ledger is required. The current PR CI is responsible for the runtime result; this document does not claim success until that step is green.

## 🌈 What Frame currently uses

At this PR's post-PR-9 base and branch:

- `package.json` declares Electron `45.6.1`, node-hid `2.1.2`, and a Node.js tooling floor of `>=22.12.0`.
- The LedgerJS USB transports are `@ledgerhq/hw-transport-node-hid-noevents@6.36.0` and `@ledgerhq/hw-transport-node-hid-singleton@6.35.5`.
- The checked-in `package-lock.json` has been regenerated from the current manifest with npm 10 while retaining `lockfileVersion: 2`, and committed to this branch.
- A clean `npm ci --ignore-scripts` passed against the regenerated lockfile. The main CI is rerunning the setup with Node 22.12.0 to satisfy the engines declared by Electron 45 and the newer dependency graph.

The `node-hid@2.1.2` package metadata declares:

- `binary.napi_versions: [3]`;
- `install: prebuild-install --runtime napi || node-gyp rebuild`;
- `node-addon-api` as its native binding helper;
- `main: ./nodehid.js`, which loads the native binding when the HID APIs are called.

Requiring the JavaScript wrapper alone is not sufficient: the smoke test calls `devices()` or, for newer node-hid versions, `devicesAsync()` to force native loading.

## 🌈 Why the Electron 24 table does not prove an Electron 45 failure

Electron 45.6.1 embeds Node.js 24.22.0. Node.js 24 supports Node-API version 10; the Node-API compatibility matrix lists version 3 as available in Node.js 10 and all later versions. The old add-on does not request a Node-API feature newer than v3.

The compatibility direction is important: an add-on compiled against an older stable Node-API can load in a runtime that exposes a newer Node-API. This differs from a classic V8/Node ABI add-on, which is generally tied to a specific runtime ABI.

Upstream references:

- node-hid README: https://github.com/node-hid/node-hid#platform-support
- node-hid v2.1.2 package metadata: https://github.com/node-hid/node-hid/blob/v2.1.2/package.json
- Node.js Node-API compatibility matrix: https://nodejs.org/api/n-api.html#node-api-version-matrix
- Electron 45 release notes: https://www.electronjs.org/blog/electron-45-0
- Electron native modules guidance: https://www.electronjs.org/docs/latest/tutorial/using-native-node-modules

## 🌈 Installation and native rebuild policy

Frame deliberately installs npm dependencies with `--ignore-scripts`. The LavaMoat `allowScripts` policy continues to deny the `node-hid` package's own lifecycle script. This avoids running its prebuild download/source-build script as an unreviewed side effect of npm installation.

The root package already declares:

```json
"postinstall": "electron-builder install-app-deps"
```

The setup scripts now invoke that root postinstall explicitly after the LavaMoat policy check. This delegates native dependency rebuilding to electron-builder, targeting the Electron version in the application rather than the host Node.js ABI.

The npm install also surfaced one new LavaMoat policy entry: `electron-builder>app-builder-lib>electron-builder-squirrel-windows>electron-winstaller`. Its install script only selects and copies the host-architecture 7-Zip executable and DLL into the package's expected paths. Frame explicitly allows this one script; no blanket third-party script permission is added.

The Node.js tooling minimum was raised from 18.12.1 to 22.12.0 because Electron 45, `@electron/get`, and other locked dependencies now declare that minimum. The compile/test and release build workflows use Node 22.12.0 as well.

References:

- electron-builder recommends `electron-builder install-app-deps` to match native dependencies to Electron: https://www.electron.build/v26/docs/
- electron-builder native dependency rebuild configuration: https://www.electron.build/v26/docs/configuration/
- electron-winstaller's architecture-selection script: https://github.com/electron/windows-installer/blob/v5.4.0/script/select-7z-arch.js

## 🌈 Why the eventual Ledger migration must move node-hid with the transport

There is a larger upstream deprecation issue than the old Electron support table. Ledger states that LedgerJS packages (`hw-app-*` and `hw-transport-*`) were deprecated in September 2026 and that integrations should move to the Device Management Kit (DMK).

The DMK transport replacement is `@ledgerhq/device-transport-kit-node-hid`. Its current implementation consumes the newer asynchronous node-hid surface (`devicesAsync` and `HIDAsync`), and the Device SDK workspace currently declares `node-hid@^3.2.0`. It is therefore not safe to bump only Frame's top-level node-hid while the old LedgerJS transport packages still pin `node-hid@2.1.2`; that can leave multiple copies and does not complete the API migration.

There is also a concrete multi-device blocker in the current upstream DMK Node HID transport:

1. Discovery deduplicates devices using vendor ID + product ID, so two physical Ledger devices of the same model collapse into one entry.
2. USB attach/detach and reconnect matching also use vendor/product IDs and choose the first match. Changing only the discovery key is not enough to maintain unique physical-device identity through hot-plug and reconnect.
3. Frame's existing Ledger adapter tests explicitly require two simultaneous devices to remain distinct.

The DMK migration also needs to replace the legacy hashed-only `signEIP712HashedMessage` call with full typed-data signing, while preserving Frame's callback interface, signer identity, account derivation, and reconnect behavior.

## 🌈 Decision and remaining validation

- Do not claim that `node-hid@2.1.2` fails on Electron 45 based only on the Electron 24 test-table boundary.
- Do not upgrade the top-level node-hid in isolation while the old LedgerJS transport packages remain.
- Keep the node-hid lifecycle script blocked; use the explicit Electron Builder native rebuild path.
- Test native loading inside Electron 45 using the new smoke test. The CI result is authoritative for whether the currently installed binary can load.
- Migrate LedgerJS to DMK only with a transport that preserves multiple same-model devices and hot-plug identity.
- No physical Ledger hardware test is claimed.
