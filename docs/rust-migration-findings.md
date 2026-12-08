# 🌈 Frame Rust Migration: Repository Findings and Incremental Plan

> 🌈 **Status:** incremental migration record; four earlier slices are merged, and this branch adds five more compatibility-preserving domain/helper migrations  
> 🌈 **Repository snapshot reviewed:** `danimesq/frame-rust`, `develop` baseline at merge commit `6e29e0daf17f1d74c32af7e0e814d6b33793880b`  
> 🌈 **Scope:** findings from the initial Rust-backend migration review, implemented migration slices, and proposed follow-up work. Implemented behavior and proposals are labeled separately.

## 🌈 1. Executive summary

The Frame codebase is not just an Electron wrapper around a web page. Electron currently provides the desktop lifecycle, multiple native windows, embedded DApp browsing, IPC, system integration, and the host process for the wallet backend. React is used for several application-owned surfaces, while remote DApps are rendered separately inside Electron `BrowserView` instances.

The safest migration is incremental:

1. Keep the Electron + React application runnable.
2. Introduce a Rust workspace and a small, versioned boundary between the existing application and Rust.
3. Move isolated domain and protocol logic first, with compatibility tests against the existing TypeScript implementation.
4. Build a Slint + native WebView proof of concept around the existing DApp window.
5. Replace additional windows and backend services only after their behavior has been characterized and their Rust replacements pass compatibility tests.

The working principle is:

**Do not remove an existing implementation until its replacement is tested, integrated, and has a rollback path.**

This is a migration by replaceable components, not a one-shot rewrite and not a mechanical translation of every `node_modules` dependency into a Cargo crate.

## 🌈 2. Current application architecture

### 🌈 2.1 Main process and renderer

The application currently uses:

- Electron 23 as the desktop runtime.
- TypeScript and JavaScript in the main process.
- React 18 for application-owned renderer interfaces.
- `react-restore` for shared renderer state.
- Parcel for renderer bundles.
- An Electron IPC bridge between renderer windows and the main process.

Useful entry points:

- [`package.json`](../package.json): scripts, Electron/React/Parcel dependencies, and build configuration.
- [`main/index.ts`](../main/index.ts): Electron startup, IPC handlers, application lifecycle, and initialization of wallet services.
- [`main/store/index.ts`](../main/store/index.ts): shared application state and persistence wiring.
- [`app/dash/index.js`](../app/dash/index.js) and [`app/tray/index.js`](../app/tray/index.js): React renderer initialization.

### 🌈 2.2 Wallet backend and system-wide API

The main process currently owns the wallet services, including:

- Accounts and request lifecycle: [`main/accounts/index.ts`](../main/accounts/index.ts).
- Signers and hardware signer adapters: [`main/signers/index.ts`](../main/signers/index.ts).
- EVM provider and transaction/request handling: [`main/provider/index.ts`](../main/provider/index.ts).
- Chain connections: [`main/chains/index.js`](../main/chains/index.js).
- Transaction preparation and serialization: [`main/transaction/index.ts`](../main/transaction/index.ts).
- HTTP and WebSocket API: [`main/api/index.ts`](../main/api/index.ts), [`main/api/http.ts`](../main/api/http.ts), and [`main/api/ws.ts`](../main/api/ws.ts).

The local API listens on **`127.0.0.1:1248`** and exposes HTTP and WebSocket transports. This is a core part of Frame's system-wide Web3 design: browsers, command-line tools, and native applications can communicate with Frame without being embedded in its UI.

**Migration constraint:** preserve the existing externally observable JSON-RPC behavior, permission decisions, subscriptions, and connection lifecycle while the implementation behind them changes. Do not migrate the HTTP/WebSocket server, provider, permissions, and signer flows as one coupled change.

The current HTTP handler sets permissive CORS response headers, while protected RPC methods are additionally checked through origin and account-permission logic. Treat this as existing behavior to characterize and review, not as a security design to copy blindly into a new transport.

## 🌈 3. Window inventory

The current window manager is concentrated in [`main/windows/index.ts`](../main/windows/index.ts). It creates several distinct Electron windows with different responsibilities.

| Surface | Current role | Relevant source | Migration assessment |
|---|---|---|---|
| Tray | Compact, summonable wallet surface; system tray interaction, focus and auto-hide behavior | `main/windows/index.ts`, `main/windows/systemTray.ts`, `app/tray/` | Important, but tightly coupled to OS behavior and shared state |
| Dashboard | Accounts, networks, settings, and other management UI; shown beside the Tray | `main/windows/index.ts`, `app/dash/` | Larger React surface; migrate after UI/backend boundaries exist |
| Onboard | First-run setup and onboarding slides | `main/windows/index.ts`, `app/onboard/` | A possible later Slint window; not as technically revealing as the DApp shell |
| Notify | Migration notice related to Pylon, with close-triggered state transitions | `main/windows/index.ts`, `app/notify/` | Small UI, but coupled to migration state and onboarding |
| DApp Frame | Separate application-owned window that hosts a DApp shell and an embedded remote page | `main/windows/frames/`, `app/dapp/` | **Recommended first native UI proof of concept** |

### 🌈 3.1 The DApp window is a real, separate Frame window

The DApp frame is not merely a link that opens the operating system's default browser.

The code path is:

1. [`main/windows/frames/index.ts`](../main/windows/frames/index.ts) observes frame state and creates/destroys frame instances and views.
2. [`main/windows/frames/frameInstances.ts`](../main/windows/frames/frameInstances.ts) creates a separate Electron `BrowserWindow`, loads Frame's bundled `dapp.html`, and positions the window.
3. [`main/windows/frames/viewInstances.ts`](../main/windows/frames/viewInstances.ts) creates an Electron `BrowserView` for the remote DApp and attaches or removes it from the frame window as the active view changes.
4. [`app/dapp/App.js`](../app/dapp/App.js) provides the application-owned shell: loading state, load failure state, and the Mainnet-required message for the built-in Send DApp.

This separation is valuable. The React DApp shell is relatively small; the remote DApp itself is not rendered by that React component.

### 🌈 3.2 Do not confuse DApp Frame with external links

[`main/windows/window.ts`](../main/windows/window.ts) also contains `openExternal()`, which delegates approved URLs to Electron's `shell.openExternal()`. That launches the user's default external application/browser; it is different from the application-owned DApp Frame and its embedded BrowserView.

The DApp Frame is therefore the better candidate when the goal is to replace an Electron-owned window with a Slint-owned window while retaining embedded web content.

## 🌈 4. DApp Frame: native UI opportunity and security boundary

### 🌈 4.1 Proposed separation

The first Slint UI should replace only the application-owned DApp shell and window chrome. The DApp website should remain web content hosted by a native WebView component.

Proposed shape:

```text
Slint window
├── Frame chrome / toolbar
├── Loading and error states
└── Native WebView child
    └── Remote DApp
```

A candidate Rust WebView implementation is [Wry](https://github.com/tauri-apps/wry). Slint exposes a native window handle through its `raw-window-handle-06` feature; Wry can create a child WebView using a compatible window handle.

References:

- [Slint `Window::window_handle()`](https://docs.slint.dev/latest/docs/rust/slint/struct.Window.html)
- [Slint `WindowHandle`](https://docs.slint.dev/latest/docs/rust/slint/struct.WindowHandle.html)
- [Wry `WebViewBuilder`](https://docs.rs/wry/latest/wry/struct.WebViewBuilder.html)
- [Wry platform considerations](https://docs.rs/wry/latest/wry/)

This is a **proof-of-concept direction, not a confirmed drop-in integration**. The native handle is only available after the window has been created by the window manager. The Slint and Wry event-loop integration, focus behavior, sizing, and child-window lifecycle need to be tested.

### 🌈 4.2 Linux and WebView differences

Wry's documented child-WebView path has platform-specific constraints:

- Windows: child WebViews are supported.
- macOS: child WebViews are supported.
- Linux/X11: child WebViews are supported, but their bounds need explicit management.
- Linux/Wayland: Wry documents `build_as_child` as unsupported. Its GTK-based `build_gtk` path is the documented option when X11 and Wayland support are both required.

Wry also uses the platform WebView engine rather than providing one bundled Chromium engine everywhere. That means engine behavior and capabilities can differ between Windows, macOS, and Linux.

**Do not promise Linux Wayland support based only on a successful X11 POC.** Test the exact Slint backend, Wry integration route, GTK event-loop handling, and supported desktop sessions.

### 🌈 4.3 The existing BrowserView security behavior must be preserved

The current implementation does more than load a URL. In [`main/windows/frames/viewInstances.ts`](../main/windows/frames/viewInstances.ts), Frame:

- derives the ENS and session identifier from the DApp URL;
- creates a persistent Electron session partition using `persist:${ens}`;
- sets a `__frameSession` cookie for the view;
- checks the requesting frame and URL;
- verifies the ENS/session pair through `server.sessions.verify()`;
- assigns the DApp ENS to the outgoing `Origin` header for accepted app requests;
- cancels requests that do not match the expected frame/session flow;
- removes the session and destroys the WebContents when the view is destroyed.

The window creation code also blocks navigation, webview attachment, and new-window creation by default.

These are security-relevant behaviors, not incidental implementation details.

Before replacing BrowserView, the POC must establish equivalent behavior for at least:

1. Per-DApp persistent storage and session isolation.
2. Cookie creation, persistence, and cleanup.
3. Request validation and the current Origin-header behavior.
4. Redirect handling and navigation restrictions.
5. New-window, popup, and webview restrictions.
6. JavaScript initialization/injection behavior.
7. WebView lifecycle, focus, resize, and teardown.
8. Debugging/devtools policy in development and release builds.

Do not assume Wry exposes a direct equivalent for every Electron session hook. If a required security control cannot be implemented through Wry's public API, investigate a platform-specific adapter or another WebView architecture before proceeding.

## 🌈 5. First Rust modules: migrate by risk, not by file size

A useful first distinction is between **pure domain logic**, **protocol/security policy**, and **stateful application services**.

### 🌈 5.1 Early candidates

| Existing source | Responsibility | Recommendation |
|---|---|---|
| `main/api/validPayload.ts` | JSON-RPC payload parsing and basic shape validation | Extract parsing/validation from logging and port with malformed-input fixtures |
| `main/api/protectedMethods.ts` | Names of protected RPC methods | Centralize as explicit security policy; add parity tests before switching authority |
| `resources/domain/request/index.ts` | Request classification and display titles | Good early domain crate candidate |
| `resources/domain/signer/index.ts` | Signer types, hardware signer classification, readiness helpers | Good early domain crate candidate after defining language-neutral types |
| `resources/domain/transaction/index.ts` | Transaction fee-type helpers and Chain ID normalization | Good candidate with exact compatibility vectors |
| `resources/utils/numbers.ts` | Numeric display helpers and unlimited-value checks | Candidate, but preserve arbitrary precision and rounding semantics |
| `resources/domain/balance/index.ts` | Balance and fiat display calculations | Later than the simpler helpers because it combines decimal arithmetic and locale formatting |

### 🌈 5.2 Security-sensitive or high-coupling modules

These should not be the first replacements merely because they are important:

- `main/signatures/` and `main/crypt/`: typed-data and signature interpretation. Require known EIP-712 vectors and exact digest/signature parity.
- `main/transaction/`: transaction type selection, EIP-1559 fee population, chain configuration, signing, and serialization. Require transaction fixtures and signer compatibility tests.
- `main/provider/`: long-lived state, event subscriptions, chain routing, approval flows, and account integration.
- `main/accounts/`: account/request lifecycle, persistence, approvals, and transaction status.
- `main/signers/`: software key storage plus Ledger, Trezor, and GridPlus adapters.
- `main/chains/`: multiple network connections and state/event coordination.

These are later migration targets once protocol types, domain contracts, and backend ownership are stable.

### 🌈 5.3 Avoid floating-point loss

Token balances, transaction amounts, gas values, and wei must not be casually converted to `f64` during migration.

Preserve integer/decimal precision and the existing rounding rules. Use appropriate Ethereum integer types and explicit decimal/formatting logic. Formatting parity matters too: a Rust implementation that returns a numerically close value but displays a different amount is not automatically compatible.

## 🌈 6. Recommended incremental architecture

### 🌈 6.1 Keep the application working during the transition

Initially, leave the current `main/`, `app/`, `resources/`, and `package.json` structure in place. Add a Rust workspace alongside them.

Illustrative layout:

```text
frame-rust/
├── main/                       # Existing Electron + TypeScript
├── app/                        # Existing React renderers
├── resources/                  # Existing shared code/assets
├── test/                       # Existing tests
├── rust/
│   ├── Cargo.toml              # Workspace
│   ├── apps/
│   │   └── frame-backend/
│   │       └── src/main.rs
│   └── crates/
│       ├── frame-protocol/
│       ├── frame-domain/
│       ├── frame-rpc/
│       ├── frame-evm/
│       ├── frame-wallet/
│       ├── frame-signing/
│       └── frame-hardware/
├── docs/
└── package.json
```

Crate names and boundaries are proposals; they should be adjusted after the first working protocol boundary exists.

### 🌈 6.2 Start with a Rust sidecar process

A practical first integration is for Electron to spawn a Rust backend process. Electron remains the desktop host and current UI; Rust gradually takes over selected responsibilities behind a narrow protocol.

NDJSON over stdin/stdout is a simple initial transport:

```json
{"id":1,"method":"system.health","params":{}}
{"id":2,"method":"wallet.list","params":{}}
```

Example responses:

```json
{"id":1,"result":{"status":"ready","protocol":1}}
{"id":2,"result":[]}
```

Protocol requirements:

- Versioned handshake and explicit capability reporting.
- Request IDs and deterministic request/response correlation.
- Structured errors with stable codes.
- One JSON message per line.
- stdout reserved for protocol messages; diagnostics go to stderr.
- Bounded message sizes and robust malformed-input handling.
- Supervised startup, shutdown, crash detection, and restart policy.
- No secret material in logs; keep messages minimal and avoid unnecessary key exposure.

NDJSON is a proposed bootstrap transport, not a permanent architectural requirement. A different IPC mechanism can be considered once actual throughput, streaming, and lifecycle needs are measured.

### 🌈 6.3 Use explicit migration modes

During development, a feature can be assigned to one of these modes:

- **Legacy:** TypeScript remains authoritative.
- **Shadow:** Rust computes a comparable read-only result, but the legacy result remains authoritative.
- **Hybrid:** explicitly migrated operations use Rust; all others remain on the legacy implementation.
- **Rust:** Rust is authoritative for all migrated operations.

Never shadow or retry an operation that can cause a side effect, such as signing, submitting a transaction, or changing account state. A timeout does not prove that a request was not executed.

## 🌈 7. Suggested implementation sequence

### 🌈 Phase 0 — Baseline and behavior inventory

- Confirm install, development launch, production launch, and existing tests.
- Record the current JSON-RPC HTTP/WebSocket behavior.
- Capture fixtures for domain functions and transaction operations.
- Identify required platform capabilities for Tray and DApp windows.
- Keep this baseline runnable throughout the migration.

### 🌈 Phase 1 — Rust foundation

- Add the Cargo workspace and a `frame-backend` executable.
- Add Electron process supervision.
- Implement version handshake, health check, request IDs, structured errors, and clean shutdown.
- Add Rust formatting, lint, test, and build checks to CI.
- Keep all existing application features on the legacy implementation.

### 🌈 Phase 2 — Protocol and domain migration

- Extract and test JSON-RPC parsing/validation.
- Define protected-method policy and compatibility tests.
- Port request classification, signer classification, and Chain ID normalization.
- Add golden fixtures and compare Rust results with the TypeScript baseline.
- Use shadow mode only for deterministic, read-only operations.

### 🌈 Phase 3 — Slint + WebView proof of concept

Build a minimal native window before migrating the full DApp experience:

- Create and show a Slint window.
- Obtain its native window handle after it is realized.
- Attach a Wry WebView as a child on Windows and macOS.
- Test Linux/X11 and investigate the GTK path for Wayland.
- Verify resize, focus, close, navigation, and teardown behavior.
- Test one local controlled page before testing remote DApps.

### 🌈 Phase 4 — Native DApp Frame

- Recreate the small shell from `app/dapp/App.js` in Slint.
- Keep the remote DApp in the WebView.
- Implement the existing loading, error, and Mainnet-required states.
- Reproduce the session and request-security controls before enabling real wallet connections.
- Keep the Electron DApp Frame available as a rollback path until parity is demonstrated.

### 🌈 Phase 5 — Wallet and transaction services

Migrate transaction and wallet services in smaller vertical slices. Preserve existing state transitions and observable API behavior. Run parity tests before each slice becomes authoritative.

### 🌈 Phase 6 — Remaining native windows and Electron retirement

After the DApp POC validates the UI/WebView architecture:

- Evaluate Notify and Onboard as smaller Slint surfaces.
- Migrate Dashboard and Tray with their state and OS integration boundaries explicitly defined.
- Replace Electron lifecycle, system tray, global shortcuts, notifications, updater, and file dialogs.
- Remove React, Parcel, Electron, and Node dependencies only after their production responsibilities have been replaced and tested.

## 🌈 8. Compatibility and test requirements

At minimum, each migrated slice should have:

- Unit tests for valid and invalid inputs.
- Golden fixtures comparing TypeScript and Rust results.
- Stable error behavior where callers depend on it.
- Integration tests across the existing Electron/Rust boundary.
- HTTP and WebSocket compatibility tests for the local API.
- Permission/origin tests for protected RPC methods.
- Transaction and signature vectors before crypto-related code changes.
- DApp session-isolation, cookie, redirect, navigation, and popup tests.
- Platform tests on Windows, macOS, Linux/X11, and Linux/Wayland where support is claimed.

Do not use a successful compilation as evidence of behavioral compatibility.

## 🌈 9. Next steps after the first native module

The signer fingerprint, JSON-RPC payload validator, request-domain rules, and signer-domain rules are the first four merged JS-to-Rust slices. This fifth migration package adds five more deterministic domain/helper groups; the broader backend and UI migrations remain incremental follow-up work:

1. Define the versioned Electron/Rust protocol and its lifecycle contract.
2. Add a supervised Rust backend process for stateful services that should not live inside the Electron process.
3. Migrate isolated domain and RPC logic with golden compatibility fixtures.
4. Prototype **Slint + Wry child WebView integration** without replacing the production DApp window.
5. Reproduce BrowserView's session isolation and request controls before enabling real DApp connections.
6. Migrate additional wallet/provider services only after the contracts are stable.

The first UI migration target remains the DApp Frame because its application-owned React shell is small and separate from the remote website. The primary POC risk is not drawing the shell; it is reproducing Electron BrowserView's session isolation and request controls with a native WebView.

## 🌈 10. First JavaScript-to-Rust migration: signer fingerprint

The first production call path selected for migration is `main/crypt/index.js`:

- `main/signers/hot/index.js` uses `crypt.stringToKey(addresses.join())` while restoring stored hot signers.
- The function is synchronous and has a narrow input/output contract, so it can be replaced without changing the Electron IPC or wallet lifecycle.
- The implementation now lives in `rust/crates/frame-crypt-native` and uses the existing RustCrypto `sha2` crate for SHA-256.
- N-API-RS exposes the Rust function to the existing CommonJS module as a synchronous Node.js `Buffer`.
- The JavaScript module loads the native addon when present and preserves the original Node.js crypto implementation as a fallback. This keeps the Electron application runnable on machines without the Rust toolchain or a built native addon.
- The compile script copies the platform addon beside `compiled/main/crypt/index.js`; Electron Builder is configured to unpack that `.node` file from ASAR.
- CI requires the native addon, runs Rust unit tests, and directly loads the compiled addon for compatibility checks.

**Compatibility trap:** the old code takes the first 32 hexadecimal characters of SHA-256 and then calls `Buffer.from(hexText)` without an encoding. The stored signer ID therefore comes from 32 UTF-8/ASCII bytes containing hexadecimal characters, not from 16 raw digest bytes. The Rust implementation intentionally preserves this exact representation. Changing it would change persisted signer IDs.

This helper is a deterministic signer-store fingerprint, **not** a password KDF and not a replacement for password-based key encryption.

## 🌈 11. Second JavaScript-to-Rust migration: JSON-RPC payload validation

The next isolated production path is `main/api/validPayload.ts`, shared by both the local HTTP and WebSocket RPC handlers.

Implementation:

- `rust/crates/frame-api-core` is a reusable, ordinary Rust library. It validates the JSON-RPC request envelope from raw JSON text and has no N-API or Electron dependency.
- `rust/crates/frame-api-native` is a small N-API adapter that exposes the core validator synchronously to Node.js.
- `main/api/validPayload.ts` keeps its existing TypeScript function signature and return shape. It parses with JavaScript first, asks Rust to validate the same source text, and normalizes falsy/missing `params` to an empty array.
- If the addon is missing, cannot load, or Rust's JSON parser cannot represent an input that JavaScript has already accepted, the original JavaScript validation remains the fallback.
- The HTTP and WebSocket handlers keep importing the same `validPayload` function. No socket lifecycle, provider dispatch, origin handling, permission logic, or Electron IPC contract changes.

**Compatibility rules retained:** `id` may be a string or number; `jsonrpc` and `method` must be strings, but `jsonrpc` is not tightened to exactly `"2.0"`; missing or falsy `params` becomes `[]`; arrays and objects are accepted; truthy scalar `params` values are rejected. These are the existing Frame rules, even where they are more permissive than a strict JSON-RPC schema.

Rust returns a tri-state result through N-API: accepted, rejected, or "Rust parser could not parse this input". The third state is important because JavaScript's `JSON.parse` accepts some numeric values (for example, values that become `Infinity`) that `serde_json` cannot represent as a normal JSON number. It triggers the existing JavaScript validator instead of incorrectly rejecting a payload.

Compatibility coverage includes Rust unit fixtures, direct loading of the native addon (so the test cannot pass through the JavaScript fallback), and the existing Jest tests extended with the legacy permissive cases. Native builds are required in CI; a local environment without Rust can still run the Electron application through the JavaScript fallback.

## 🌈 12. Third JavaScript-to-Rust migration: request-domain rules

The third isolated migration is `resources/domain/request/index.ts`. It contains deterministic request classification, cancelability rules, and the labels shown in account-request views.

Implementation:

- `rust/crates/frame-request-core` contains the reusable, pure Rust domain rules. It has no Electron or N-API dependency.
- `rust/crates/frame-request-native` exposes those rules synchronously through N-API.
- The existing TypeScript module keeps the same exports, type guards, and public value shapes. It delegates classification and title lookup to Rust when the native addon is available and retains the original rules as a fallback.
- `getSignatureRequestClass` remains in TypeScript. It is a presentation-only transformation backed by JavaScript's Unicode casing behavior; moving it would introduce avoidable cross-language edge cases.
- No request lifecycle, account state, signing, transaction execution, approval flow, or IPC behavior is changed.

**Compatibility rules retained:** the terminal statuses that cannot be cancelled are exactly `sent`, `sending`, `verifying`, `confirming`, `confirmed`, `error`, and `declined`. Signature types remain `sign`, `signTypedData`, and `signErc20Permit`; typed-message signature types remain `signTypedData` and `signErc20Permit`; transaction classification remains an exact match for `transaction`. The account-view title map preserves its eight existing request types and labels.

Coverage includes Rust unit tests, existing TypeScript-facing Jest tests for every export and edge case, and a direct native-addon test that loads the compiled `.node` file so the check cannot pass through the fallback. CI builds the addon as part of the existing Rust native build and checks it in the ASAR unpack configuration.

## 🌈 13. Fourth JavaScript-to-Rust migration: signer-domain rules

The fourth isolated migration is `resources/domain/signer/index.ts`. It contains signer-type lookup, hot/hardware classification, readiness checks, and selection of unavailable hardware signers.

Implementation:

- `rust/crates/frame-signer-core` is a reusable, pure Rust crate with no Electron or N-API dependency.
- `rust/crates/frame-signer-native` exposes the domain functions synchronously through N-API.
- The existing TypeScript module retains the same exports, `Type` enum, input shapes, and return values. It prefers the Rust addon when available and preserves the original TypeScript logic as a fallback.
- JavaScript continues to perform Unicode-aware `toLowerCase()` before hot/hardware classification. Rust compares the resulting canonical signer names, avoiding a cross-language Unicode casing change.
- `findUnavailableSigners` passes only type and status strings to Rust. Rust returns matching indices, and TypeScript maps those indices back to the original Signer instances. Device objects are not serialized or cloned.
- The native addon is included in the shared multi-platform build and Electron Builder's ASAR unpack list.

**Compatibility rules retained:** `getSignerType` remains exact and case-sensitive for the five existing values (`ring`, `seed`, `trezor`, `ledger`, and `lattice`). Display classification treats Ring and Seed as `hot`, preserving the original type string for other signers. Hardware detection is case-insensitive for Ledger, Trezor, and Lattice. Readiness requires the exact status `ok`. Unavailable-signer filtering first checks hardware classification without case sensitivity, then uses exact type equality and excludes only signers whose status is exactly `ok`.

The migration does not change signer device discovery, device connection, key derivation, address derivation, signing, transport adapters, or account state.

Coverage includes Rust unit tests, expanded Jest tests for all public helpers, and a direct native-addon test that loads the compiled `.node` file so the check cannot pass through the JavaScript fallback. CI runs the new native test through the existing `test:rust-native` script.

## 🌈 14. Fifth migration package, part 1: account-domain rules

This package moves the deterministic account helpers in resources/domain/account/index.ts into the shared Rust domain core.

- Address comparison receives strings that JavaScript has already lowercased. This keeps JavaScript's Unicode-aware casing behavior at the boundary while Rust performs exact equality.
- Account creation ordering moves to Rust. It preserves the legacy priority for new accounts, descending timestamp ordering within that group, and descending block ordering for indexed accounts.
- The Rust comparator follows JavaScript parseInt prefix behavior for decimal and 0x-prefixed values. It returns the raw numeric difference, including NaN for malformed values, because Array.sort treats a NaN comparator result as zero.
- Default account-name generation remains in TypeScript because it depends on the existing signer display helper.

The TypeScript exports and the original Signer/Account objects remain unchanged. When the addon is unavailable, the original TypeScript implementation remains active.

## 🌈 15. Fifth migration package, part 2: balance-domain rules

This package moves three deterministic balance helpers while deliberately leaving monetary display formatting in JavaScript.

- Balance ordering moves to Rust. JavaScript passes BigNumber values as exact decimal strings using toFixed; Rust compares the decimal strings without converting them to f64.
- The existing order remains descending total value, then descending token balance. NaN subtraction results stop comparison before the secondary balance tie-breaker, matching the prior BigNumber behavior.
- Native-currency sentinel matching and Token ID construction move to Rust. Address lowercasing and chain ID string conversion remain in JavaScript at the input boundary.
- Balance creation, arithmetic, rounding, Intl.NumberFormat presentation, USD formatting, and display-value generation stay in TypeScript. No token amount or currency value is converted through a floating-point Rust representation.

This boundary intentionally prioritizes exact display and financial precision over maximizing the number of lines moved.

## 🌈 16. Fifth migration package, part 3: transaction type classification

The transaction helper typeSupportsBaseFee now uses the Rust implementation of the legacy parseInt(type || '0') === 2 rule. usesBaseFee delegates through the same migrated function.

normalizeChainId remains in TypeScript. It combines ethereumjs hex validation, JavaScript Number coercion, and Number.toString(16) formatting across string and numeric inputs. Moving that conversion without an exhaustive compatibility contract could change accepted values or precision. Existing behavior and error messages are therefore retained on the JS side.

No transaction signing, gas calculation, fee selection, submission, or RPC dispatch behavior is changed.

## 🌈 17. Fifth migration package, part 4: network helpers

The shared Rust core now implements the boolean network rules used by resources/utils/chains.ts:

- isNetworkConnected combines the primary and secondary connected states.
- isNetworkEnabled returns the network enabled flag.
- chainUsesOptimismFees recognizes the existing seven configured chain IDs.

The TypeScript wrapper dispatches to Rust only when the connection states have the expected boolean shape. Missing or incomplete connection objects retain the original JavaScript short-circuit behavior. The chain list and returned booleans remain unchanged.

## 🌈 18. Fifth migration package, part 5: text and hex utilities

Two deterministic helpers in resources/utils/index.ts now use Rust:

- matchFilter performs the existing space-separated, all-terms-must-match-any-property search. JavaScript lowercases the filter and truthy properties before calling Rust, preserving JavaScript Unicode casing at the boundary and the original literal-space splitting behavior.
- isNonZeroHex rejects only an empty value, 0x, and 0x0. It does not normalize case or validate arbitrary hexadecimal syntax, matching the original helper exactly.

Other generic utilities, address checksumming, random generation, debounce behavior, and numeric conversions remain in TypeScript.

### 🌈 Shared native integration and validation

All five groups use one reusable frame-domain-core Rust library and one frame-domain-native N-API adapter. The compiled addon is placed at compiled/resources/domain/frame_domain_native.node and included in Electron Builder's ASAR unpack configuration.

The TypeScript modules share resources/domain/native.ts to load the addon optionally. Native-load failures keep the existing JavaScript fallbacks available. The build script includes the shared addon in the normal platform build, including the existing universal macOS path.

Coverage includes Rust unit tests for each group, expanded Jest tests through the existing public TypeScript modules, and scripts/test-rust-domain.js, which loads the .node binary directly so the native checks cannot pass through JavaScript fallbacks. The Cargo workspace test and native compatibility test scripts include the new crate and addon.

The authoring environment does not include a Rust toolchain. Cargo compilation and execution of the native binary must therefore be confirmed by GitHub Actions; this document does not claim local Cargo validation.

## 🌈 19. Source map

Repository sources reviewed:

- [Main process entry](../main/index.ts)
- [Package and build configuration](../package.json)
- [Local API startup](../main/api/index.ts)
- [HTTP RPC handler](../main/api/http.ts)
- [WebSocket RPC handler](../main/api/ws.ts)
- [Protected RPC method list](../main/api/protectedMethods.ts)
- [Payload validation](../main/api/validPayload.ts)
- [Accounts](../main/accounts/index.ts)
- [Signers](../main/signers/index.ts)
- [Provider](../main/provider/index.ts)
- [Transaction logic](../main/transaction/index.ts)
- [Request domain helpers](../resources/domain/request/index.ts)
- [Signer domain helpers](../resources/domain/signer/index.ts)
- [Account domain helpers](../resources/domain/account/index.ts)
- [Balance domain helpers](../resources/domain/balance/index.ts)
- [Shared Rust domain addon loader](../resources/domain/native.ts)
- [Transaction domain helpers](../resources/domain/transaction/index.ts)
- [Balance domain helpers](../resources/domain/balance/index.ts)
- [Number utilities](../resources/utils/numbers.ts)
- [Legacy signer fingerprint wrapper](../main/crypt/index.js)
- [Rust N-API crypt implementation](../rust/crates/frame-crypt-native/src/lib.rs)
- [Rust addon build script](../scripts/build-rust-crypt.js)
- [Native addon compatibility test](../scripts/test-rust-crypt.js)
- [Reusable Rust JSON-RPC validator](../rust/crates/frame-api-core/src/lib.rs)
- [Rust N-API API adapter](../rust/crates/frame-api-native/src/lib.rs)
- [Native API compatibility test](../scripts/test-rust-api.js)
- [Reusable Rust request-domain rules](../rust/crates/frame-request-core/src/lib.rs)
- [Rust N-API request adapter](../rust/crates/frame-request-native/src/lib.rs)
- [Native request-domain compatibility test](../scripts/test-rust-request.js)
- [Reusable Rust signer-domain rules](../rust/crates/frame-signer-core/src/lib.rs)
- [Rust N-API signer adapter](../rust/crates/frame-signer-native/src/lib.rs)
- [Native signer-domain compatibility test](../scripts/test-rust-signer.js)
- [Shared reusable Rust domain core](../rust/crates/frame-domain-core/src/lib.rs)
- [Shared Rust N-API domain adapter](../rust/crates/frame-domain-native/src/lib.rs)
- [Five-domain native compatibility test](../scripts/test-rust-domain.js)
- [Network utility helpers](../resources/utils/chains.ts)
- [Text and hex utility helpers](../resources/utils/index.ts)
- [Window manager](../main/windows/index.ts)
- [Window creation and external links](../main/windows/window.ts)
- [DApp frame manager](../main/windows/frames/index.ts)
- [DApp frame instance](../main/windows/frames/frameInstances.ts)
- [DApp WebView/session management](../main/windows/frames/viewInstances.ts)
- [DApp React shell](../app/dapp/App.js)
- [Onboard React shell](../app/onboard/App/index.jsx)
- [Notify React shell](../app/notify/App/index.jsx)

External technical references:

- [Slint Rust documentation](https://docs.slint.dev/latest/docs/rust/slint/)
- [Slint native window handle](https://docs.slint.dev/latest/docs/rust/slint/struct.Window.html)
- [Wry WebViewBuilder documentation](https://docs.rs/wry/latest/wry/struct.WebViewBuilder.html)
- [Wry platform considerations](https://docs.rs/wry/latest/wry/)

## 🌈 20. Sixth migration round: gas and transaction backend rules

This round extends the existing shared `frame-domain-core` and `frame-domain-native` addon. It does not add another native binary or change the Electron process boundary.

### Fee-history estimator

The deterministic calculation behind `main/chains/gas/index.ts` now runs in Rust:

- Applies the same five fallback sampling strategies, recent-block limit, gas-used-ratio boundaries, and percentile selection.
- Preserves the original IEEE-754 number arithmetic and the existing two-block 12.5% base-fee buffer.
- Preserves JavaScript's default string-based array sorting for the median reward. The TypeScript boundary passes exact `String(number)` sort keys (including exponent formatting) to Rust; the native core sorts by those keys, not numerically.
- Applies the Polygon 30 gwei minimum priority fee inside the native calculation. OP Stack still selects percentile band 1 and average mode at the JavaScript boundary.
- Keeps RPC fee-history retrieval and hexadecimal output conversion in TypeScript.

The fee-history values remain JavaScript numbers at the boundary because the existing RPC path already decodes them that way. This is a behavioral migration, not a new arbitrary-precision fee-history format.

### Transaction and signer rules

The shared Rust core now handles:

- EIP-1559 signer firmware compatibility for Seed, Ring, Ledger, Trezor, and Lattice, including the Trezor One-specific version boundary.
- Exact recognition of the legacy `0x2` transaction type used by London-to-legacy conversion.
- Chain-specific maximum-fee policy, preserving the existing chain lists and default caps.
- Classification into contract deployment, external data send, contract call, or native transfer, with the original condition precedence.
- Exact integer addition of decimal or hexadecimal fee strings for maxFeePerGas. Inputs that are not supported integer forms fall back to the existing BigNumber implementation.
- The maximum-total-fee guard, including radix-16 parseInt behavior and the existing Number arithmetic.
- The EIP-2612 Permit schema check used by signature identification.

### Boundaries deliberately retained in JavaScript

The Rust migration does not move RPC calls, Store access, request monitoring, transaction population, EthereumJS transaction construction, signing callbacks, hardware communication, or signature cryptography. Those paths depend on Electron lifecycle, mutable application state, external libraries, or device APIs.

The existing TypeScript exports remain the integration surface. They use the shared native addon when available and retain JavaScript/BigNumber fallbacks when it is not. The direct native compatibility script now exercises the migrated gas and transaction rules without allowing the fallback to satisfy those checks. It includes an exponent-formatting fixture to ensure the median uses the exact JavaScript sort keys.

The authoring environment has Node.js but no `cargo` or `rustc`. Rust compilation, unit tests, TypeScript compilation, and the direct native test must therefore be verified by the pull request's CI. No local Rust build success is claimed.

### Additional source map

- [Gas fee-history estimator](../main/chains/gas/index.ts)
- [Transaction helpers](../main/transaction/index.ts)
- [Provider fee guard](../main/provider/helpers.ts)
- [Typed signature identification](../main/signatures/index.ts)
- [Updated native compatibility test](../scripts/test-rust-domain.js)

---

## 🌈 21. Dedicated Rust CI

The new [Rust CI workflow](../.github/workflows/rust-ci.yml) isolates native backend validation from the broader Electron build:

- Pull requests run it when Rust crates, native wrappers, migrated backend modules, or native build/test scripts change.
- The Rust job checks formatting, runs Clippy, and executes every workspace unit test.
- A cross-platform matrix builds all N-API addons and runs the direct native compatibility scripts on Linux, macOS, and Windows.
- `FRAME_REQUIRE_RUST_NATIVE=1` prevents the build script from silently treating a failed native build as an acceptable JavaScript-fallback-only run.
- Cargo artifacts are cached between runs, and the workflow requires no repository secrets.

The existing `compile-and-test.yml` remains the broader application pipeline. It already invokes the Rust workspace tests and native addon test script alongside TypeScript/Electron compilation and Jest. The dedicated workflow gives Rust a separately visible check suite and adds cross-platform native-addon loading to pull requests.

A workflow file alone cannot override repository-level GitHub Actions settings. If this fork has Actions disabled, its owner must enable workflows in the repository's Actions settings before GitHub will execute the new checks.

🌈 **Implementation status:** the signer fingerprint, JSON-RPC payload validator, request-domain rules, and signer-domain rules use their existing Rust crates and N-API addons. The subsequent migration rounds add account, balance, transaction-type, network, text/hex, gas-estimation, signer-compatibility, transaction-classification, fee-policy, fee-guard, and Permit-schema rules behind the shared Rust domain core and addon, with TypeScript fallbacks. Monetary display formatting, Chain ID normalization, RPC orchestration, transaction population/signing, hardware transports, and mutable Store workflows remain in JavaScript. The separate Rust backend process, Slint window, and Wry WebView remain proposed work and are not claimed to be implemented.
