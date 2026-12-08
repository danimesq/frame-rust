# 🌈 Node HID compatibility with Electron 45

_Last reviewed: 2026-12-08_

## 🌈 Summary

The repository's current **node-hid 2.1.2** is not known to be ABI-incompatible with Electron 45. Its package metadata declares Node-API (N-API) version 3, and its install script requests an N-API prebuild. Electron 45 embeds Node.js 24.22.0, whose runtime supports Node-API version 10. Node-API is backward-compatible across later Node.js releases for add-ons built against earlier stable versions.

The README's Electron support table ending at Electron 24 is a published test-coverage range, not a stated maximum. The same README explicitly says future Node/Electron versions should work because node-hid is based on N-API. This makes Electron 45 a validation gap, not proof of a binary ABI break.

The new test:node-hid-electron smoke test loads the exact node-hid package resolved from the installed Ledger transport, checks its declared Node-API requirement against Electron's runtime, and calls its device-enumeration API. It does not open a device or send any command.

## 🌈 What the repository currently uses

At the develop base for this work:

- package.json declares Electron 45.6.1 and node-hid 2.1.2.
- The LedgerJS transport packages are @ledgerhq/hw-transport-node-hid-noevents and @ledgerhq/hw-transport-node-hid-singleton.
- The checked-in package-lock.json still records Electron 23.1.3 and older Ledger transport versions (6.30.5 / 6.31.5), despite the newer versions in package.json. The lockfile therefore needs a separate reconciliation before npm ci can serve as a reliable validation of the current manifest. This investigation deliberately does not claim a clean install from that stale lockfile.

The node-hid 2.1.2 package metadata declares:

- binary.napi_versions: [3];
- install: prebuild-install --runtime napi || node-gyp rebuild;
- node-addon-api as its native binding helper.

The native C++ binding is loaded lazily when the HID enumeration/opening API is called. Requiring the JavaScript wrapper alone is not a sufficient native-load test, so the smoke test calls devices() or devicesAsync().

## 🌈 Why the Electron 24 table does not prove an Electron 45 failure

Electron 45.6.1 embeds Node.js 24.22.0. Node.js 24 supports Node-API version 10; the Node-API compatibility matrix lists version 3 as available in Node.js 10 and all later versions. The old add-on does not request a Node-API feature newer than v3.

The compatibility direction is important: an add-on compiled against an older stable Node-API can load in a runtime that exposes a newer Node-API. This differs from a classic V8/Node ABI add-on, which is generally tied to a specific runtime ABI.

Upstream references:

- node-hid README: https://github.com/node-hid/node-hid#platform-support
- node-hid v2.1.2 package metadata: https://github.com/node-hid/node-hid/blob/v2.1.2/package.json
- Node.js Node-API compatibility matrix: https://nodejs.org/api/n-api.html#node-api-version-matrix
- Electron 45 release notes: https://www.electronjs.org/blog/electron-45-0
- Electron native modules guidance: https://www.electronjs.org/docs/latest/tutorial/using-native-node-modules

## 🌈 The actual installation risk in Frame

Frame intentionally installs npm packages with --ignore-scripts, and LavaMoat's allowScripts policy currently denies the node-hid lifecycle script. That is a security policy decision, but it also means node-hid's own prebuild-download / source-build command is not run as part of the ordinary npm install.

The root package already declares postinstall: electron-builder install-app-deps. However, the setup scripts explicitly skip npm lifecycle scripts. The updated setup commands now invoke this root postinstall command explicitly after the LavaMoat script allowlist step. This uses electron-builder's documented native-dependency rebuild path without broadly enabling third-party lifecycle scripts.

References:

- electron-builder v26 recommends electron-builder install-app-deps to match native dependencies to the Electron runtime: https://www.electron.build/v26/docs/
- electron-builder native dependency rebuild option: https://www.electron.build/v26/docs/configuration/

## 🌈 Why the eventual Ledger migration should move node-hid with the transport

There is a larger upstream deprecation issue than the old Electron support table. Ledger states that LedgerJS packages (hw-app-* and hw-transport-*) were deprecated in September 2026 and that integrations should move to the Device Management Kit (DMK).

The DMK transport replacement is @ledgerhq/device-transport-kit-node-hid. Its current implementation consumes the newer asynchronous node-hid surface (devicesAsync and HIDAsync), and the Device SDK workspace currently declares node-hid ^3.2.0. It is therefore not safe to bump only Frame's top-level node-hid while the old LedgerJS transport packages still pin node-hid 2.1.2; that can leave multiple copies and does not complete the API migration.

The migration should be coordinated:

1. Replace LedgerJS app and transport packages with the DMK transport and Ethereum signer kit.
2. Adapt the signer adapter to DMK's session/discovery model and observable action API.
3. Move to the matching node-hid 3.x line as part of that migration.
4. Keep the Electron smoke test and run it on Linux, macOS, and Windows.
5. Add real-device checks for discovery, connect/reconnect, address derivation, message signing, and typed-data signing.

Upstream references:

- Ledger's LedgerJS deprecation notice: https://developers.ledger.com/docs/news
- LedgerJS to DMK migration guide: https://developers.ledger.com/docs/device-interaction/dmk-ts/integration/migrations/ledgerjs-to-dmk
- DMK Node HID transport: https://www.npmjs.com/package/@ledgerhq/device-transport-kit-node-hid

## 🌈 Decision

- Do not claim that node-hid 2.1.2 fails on Electron 45 based only on the Electron 24 test-table boundary.
- Do not upgrade the top-level node-hid in isolation while the old LedgerJS transport packages remain.
- Explicitly run electron-builder's native dependency setup after script-restricted npm installation.
- Use the Electron runtime smoke test as a baseline; complete the DMK transport/signer migration as a coordinated follow-up in this PR.
- No real Ledger hardware test has been run by this documentation change.
