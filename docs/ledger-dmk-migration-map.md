# 🌈 LedgerJS to DMK migration map

_Last reviewed: 2026-12-08. This document records source-level findings for PR #10; it is not a claim that the migration has been implemented._

## 🌈 Why a package-only upgrade is unsafe

Frame's current Ledger integration is built around the legacy LedgerJS transport and app APIs:

- `main/signers/ledger/adapter.ts` calls `getLedgerDevices()`, subscribes to `TransportNodeHid.listen()`, and manually tracks attach/detach events by HID path.
- `main/signers/ledger/Ledger/index.ts` opens the device path through `TransportNodeHid.open()`, owns a request queue, polls the Ethereum app for lock/status changes, and handles the reconnect grace period.
- `main/signers/ledger/Ledger/eth.ts` wraps `@ledgerhq/hw-app-eth` for address derivation, message signing, transaction signing, and typed-data signing.

The replacement is not a drop-in transport. The Device Management Kit (DMK) uses device sessions, session-state observables, and signer actions that return observables with cancellation. The old adapter and signer classes therefore need a coordinated lifecycle/API migration.

## 🌈 Existing behavior that must survive

The current Frame adapter explicitly supports more than one Ledger. Its tests cover two connected devices and reconnecting a device after the Ethereum app is closed. Other behavior that must remain compatible:

- Stable Frame signer IDs and existing account/store references.
- The selected derivation mode (`legacy`, `standard`, `testnet`, or `live`) and live-account limit.
- Address enumeration using a returned public key and chain code, followed by Frame's existing HD-account derivation.
- Address verification with an on-device confirmation.
- Message, transaction, and complete EIP-712 typed-data signing.
- The Frame-facing callback API and the current serialized signature/transaction formats.
- Device locking, removal, reconnect, and status updates surfaced to the existing store/UI.

These are integration requirements, not assumed DMK guarantees. Each needs tests against the replacement implementation.

## 🌈 Proposed DMK mapping

| Current Frame / LedgerJS behavior | DMK replacement | Adaptation required |
| --- | --- | --- |
| `getLedgerDevices()` and `TransportNodeHid.listen()` | `dmk.startDiscovering({ transport: nodeHidIdentifier })` or `listenToAvailableDevices({ transport: nodeHidIdentifier })` | Translate discovered devices into Frame signers; handle initial enumeration and hot-plug without a physical-device assumption in unit tests. |
| `TransportNodeHid.open(devicePath)` | `dmk.connect({ device })` | Store the returned `DeviceSessionId`; do not pass raw HID paths into the signer. |
| Manual status polling and `lock/unlock` events | `dmk.getDeviceSessionState({ sessionId })` | Map `deviceStatus`, `sessionStateType`, `currentApp`, and device metadata into Frame's existing status/name/model/appVersion fields. |
| Manual disconnect/reconnect logic | `dmk.disconnect({ sessionId })`, `dmk.reconnect({ device })`, and the session state stream | Preserve Frame's delayed removal semantics where necessary; test disconnect/reconnect on Linux, macOS, and Windows. |
| `LedgerEthereumApp.getAddress()` | `SignerEthBuilder({ dmk, sessionId }).build().getAddress(path, options)` | Consume the device-action observable; preserve the chain-code path and Frame's HD derivation behavior. |
| `LedgerEthereumApp.signMessage()` | `SignerEth.signMessage(path, message)` | Convert completed action output `{ r, s, v }` into Frame's historical signature string and error callback. |
| `LedgerEthereumApp.signTransaction()` | `SignerEth.signTransaction(path, transactionBytes)` | Preserve Frame's signer compatibility conversion and reconstruct the same serialized Ethereum transaction. |
| `signEIP712HashedMessage(domainHash, messageHash)` | `SignerEth.signTypedData(path, completeTypedData)` | Pass the complete typed-data object; the hashed-only method has no replacement in the supported DMK API. |
| `getAppConfiguration()` | `DeviceSessionState.currentApp` (or DMK's app/version command) | Preserve app-version information where the store/UI actually consumes it. |
| `RequestQueue` | DMK's per-session intent/action queue | Verify ordering and cancellation semantics; avoid recreating a second queue unless tests demonstrate a need. |

### 🌈 EIP-712 is a required behavior change

The current Frame implementation sanitizes the typed data, computes the EIP-712 domain/message hashes, then calls `signEIP712HashedMessage`. Ledger's post-September-2026 supported path is the complete-data API: `SignerEth.signTypedData(path, typedData)`. The Frame migration must pass the original complete `typedMessage.data` and keep a regression test for the existing typed-data signature format. A hash-only caller cannot be silently treated as equivalent because the new API needs the actual typed-data structure for parsing and clear-signing context.

## 🌈 A concrete blocker in the current upstream Node HID transport

The current `LedgerHQ/device-sdk-ts` implementation of `@ledgerhq/device-transport-kit-node-hid` is not yet a safe drop-in for Frame's multi-Ledger behavior:

1. In `packages/transport/node-hid/src/api/transport/NodeHidTransport.ts`, `getDevices()` creates `uniqueDevices` using a map keyed by `${vendorId}:${productId}`. Two physical Ledger devices of the same model have the same vendor/product pair, so the implementation retains only one of them.
2. The same transport associates USB attach/detach events and pending reconnections by vendor/product IDs, then selects the first matching HID device. Merely changing the discovery deduplication key to a HID path would not fix this: the event-to-device and reconnection matching paths also need a unique physical-device identity.
3. The package README explicitly notes that it currently cannot distinguish two devices of the same model over USB and avoid connecting to the same device twice.
4. The transport's README says it has been tested successfully on Node 20, while Frame's Electron 45 embeds Node 24.22.0. Our Electron smoke test is therefore still needed even after adopting the DMK transport.

Frame's current `adapter.test.js` explicitly expects two newly connected Ledgers to be recognized. Integrating the upstream transport unchanged would regress that behavior. Before replacing the legacy adapter, either the upstream transport must fix multi-device identity/deduplication or Frame must supply a tested DMK-compatible transport implementation that preserves distinct physical devices.

There is a related identity concern: DMK exposes a device ID and session ID, not the legacy HID path. Frame currently derives its signer UUID from the path and can remap a device when Windows assigns a new path on reconnect. The migration must define and test how a DMK device maps to a stable Frame signer ID across reconnects and application restarts. Do not use the transient session ID as a persistent signer ID.

## 🌈 Planned implementation order

1. Keep the Electron 45 native-load test and verify every distinct `node-hid` installation resolved from the active transport packages.
2. Resolve the DMK Node HID transport's same-model multi-device limitation before swapping out the existing adapter.
3. Introduce a single DMK service in the Electron main process, with explicit lifecycle/close handling.
4. Add a compatibility wrapper that keeps Frame's existing `Signer` callback interface while consuming DMK device-action observables and handling cancellation/error/completion states.
5. Migrate address retrieval/verification and preserve account derivation behavior.
6. Migrate message and transaction signing, retaining Frame's output normalization.
7. Migrate full EIP-712 typed data, removing the hashed-only API dependency.
8. Replace the old USB/status/reconnect tests with equivalent DMK transport/session tests, including two same-model Ledgers and Windows path changes.
9. Run compile, Jest, and native loading CI across the supported operating systems; add real Ledger hardware testing before shipping.

## 🌈 Upstream source references

- LedgerJS deprecation and DMK migration: https://developers.ledger.com/docs/news
- LedgerJS to DMK integration migration guide: https://developers.ledger.com/docs/device-interaction/dmk-ts/integration/migrations/ledgerjs-to-dmk
- Ethereum signer: https://github.com/LedgerHQ/device-sdk-ts/tree/develop/packages/signer/signer-eth
- Node HID transport: https://github.com/LedgerHQ/device-sdk-ts/tree/develop/packages/transport/node-hid
- Node HID transport README: https://github.com/LedgerHQ/device-sdk-ts/blob/develop/packages/transport/node-hid/README.md
- Device Management Kit: https://github.com/LedgerHQ/device-sdk-ts/tree/develop/packages/device-management-kit
