# 🌈 frame-rust: a reliability-first wallet

> **A wallet for the AI-coding era:** prototype quickly, then move the security-critical and performance-sensitive core into Rust without making the user's safety depend on which language a developer happens to know best.

`frame-rust` is an independent long-term direction built around the Frame wallet codebase. It is not intended to remain merely a collection of Rust ports for upstream Frame. The goal is a wallet whose design prioritizes **memory safety, security, responsiveness, and a small deployable footprint**.

## 🌈 Project purpose

AI coding tools have made it dramatically easier to prototype an application in Electron and JavaScript/TypeScript. That speed is valuable, but a wallet must not make its trust boundaries, memory safety, or attack surface a casualty of the language chosen for the prototype.

This project explores a gradual path: keep the existing Electron application usable while replacing deterministic and security-sensitive pieces with well-tested Rust components. Over time, the architecture should make the prototype-language-versus-secure-language tradeoff less relevant: the interface and product can evolve quickly while the critical core is implemented in a language designed for strong memory-safety guarantees.

## 🌈 Design priorities

- **Reliability and memory safety:** move security-sensitive domain logic into Rust, with explicit boundaries and tests.
- **Security first:** minimize unsafe code, preserve clear trust boundaries, and avoid silent native-module fallbacks in validation.
- **Speed:** reduce unnecessary runtime overhead and keep performance-critical work close to native code.
- **Small binaries:** avoid shipping a heavyweight stack where a lean native implementation is sufficient.
- **Incremental migration:** keep the current Electron app working during the transition; migrate one well-defined slice at a time.
- **Honest compatibility:** retain JavaScript/TypeScript adapters where needed, and test native implementations directly so fallback code cannot disguise a broken Rust path.

## 🌈 Gradual technology transition

The intended direction is:

1. **JavaScript/TypeScript → Rust:** migrate pure deterministic logic first, then carefully selected security-critical components. Keep orchestration, RPC, Electron integration, and existing application behavior working until their replacements are ready.
2. **Electron UI → Slint:** gradually move desktop UI surfaces to Slint as the native architecture matures. Electron remains a practical prototyping and compatibility layer during the transition, not the final constraint.
3. **Optional Bevy effects:** consider Bevy as an optional visual/effects layer, enabled only when those effects are requested. The core wallet should not need a game engine just to show a balance.

This is a roadmap, not a claim that every component has already been migrated.

## 🌈 Platform roadmap

The long-term goal is to make the wallet available beyond desktop:

- **Desktop:** native Rust application, with a lean UI and secure hardware-wallet connectivity.
- **Mobile:** native-friendly architecture that can support mobile builds.
- **Web:** a web-compatible wallet experience where security and platform constraints permit it.
- **Browser extension:** a dedicated extension surface for dapps and browser-native flows.

These targets should share as much audited domain logic as possible, while respecting each platform's security model. A single codebase does not mean pretending that desktop, browser, and mobile have identical trust boundaries.

## 🌈 Secure hardware-wallet companion

A longer-term ambition is a **Ledger Live alternative** for desktop and mobile, centered on secure hardware-wallet connections and a focused wallet experience.

The aim is not to imitate every feature indiscriminately. It is to build a trustworthy companion that can communicate with hardware devices through supported secure connection methods, provide clear transaction context, and keep signing authority on the hardware wallet. Device support and connection protocols will need platform-specific implementation and security review.

## 🌈 Current scope

Today, this repository is an incremental Rust migration of Frame's existing wallet code. The immediate work is to extract deterministic rules into a reusable Rust domain core, expose them through native bindings where appropriate, and keep the existing application functioning.

The original Frame documentation and usage information are retained below as upstream project context.

---

<h2 align="center">
  <br>
  <img src="/asset/png/FrameLogo512.png?raw=true" alt="Frame" width="150" />
  <br>
  <br>
  F R A M E
  <br>
  <br>
</h2>
<h3 align="center">System-wide Web3 for macOS, Windows and Linux :tada:</h3>
<br>
<h5 align="center">
  <a href="#features">Features</a> ⁃
  <a href="#installation">Installation</a> ⁃
  <a href="#usage">Usage</a> ⁃
  <a href="#related">Related</a>
</h5>
<br>

<img src="/asset/png/FrameExample0-6-3.png?raw=true" />

Frame is a web3 platform that creates a secure system-wide interface to your chains and accounts. Now any browser, command-line, or native application has the ability to access web3.

### Features

- **First-class Hardware Signer Support**
  - Use your GridPlus, Ledger and Trezor accounts with any dapp!
- **Extensive Software Signer Support**
  - Use a mnemonic phrase, keystore.json or standalone private keys to create and backup accounts!
- **Permissions**
  - You'll always have full control of which dapps have permission to access Frame and can monitor with full transparency what requests are being made to the network.
- **Omnichain Routing**
  - With Frame's Omnichain routing dapps can seamlessly use multiple chains at the same time, enabling truly multichain experiences.
- **Transaction Decoding**
  - By utilizing verified contract ABIs, transaction calldata can be decoded into concise and informative summaries, allowing you to sign transactions with confidence.
- **Set your own connections to Ethereum and IPFS**
  - Never be locked into using a centralized gateway
- **Menu Bar Support**
  - Frame stays out of the way and sits quietly in your menu bar until needed
- **Cross Platform**
  - MacOS, Windows and Linux!

### Talks

- [Frame at Aracon](https://www.youtube.com/watch?v=wlZWLiy2GD0)

### Installation

#### Downloads

- [Production Releases](https://github.com/floating/frame/releases)
- [Canary Releases](https://github.com/frame-labs/frame-canary/releases)

#### Arch Linux

If you use an arch-based distro, you can use an AUR Helper like [yay](https://github.com/Jguer/yay) to install Frame by running `yay -S frame-eth` or for the development version: `yay -S frame-eth-dev`.

#### Run Source

**On Ubuntu:** Run `sudo apt-get install build-essential libudev-dev`.

```bash
# Clone
› git clone https://github.com/floating/frame

# Use node v18
› nvm install 18.12.1
› nvm use 18.12.1


# Install
› npm run setup

# Run
› npm run prod
```

#### Build

```bash
› npm run bundle # Create bundle
› npm run build # Build Frame for current platform
```

### Usage

#### Connect to Frame natively

Frame exposes system-wide JSON-RPC endpoints `ws://127.0.0.1:1248` and `http://127.0.0.1:1248` that you can connect to from any app. We recommend using [eth-provider](https://github.com/floating/eth-provider) to create a connection `const provider = ethProvider('frame')` as `eth-provider` will handle any connection edge cases across browsers and environments

### Frame's injected provider

Frame also has a browser extension for injecting a Frame-connected [EIP-1193](https://github.com/ethereum/EIPs/blob/master/EIPS/eip-1193.md) provider into web apps as `window.ethereum`. This can be used to inject a connection when an app does not provide the option to connect to Frame natively.

### Related

- [Frame Chat](https://discord.gg/UH7NGqY) - Feel free to drop in and ask questions!
- [Frame Browser Extension](https://github.com/frame-labs/frame-extension) - Use Frame with any web dapp
- [eth-provider](https://github.com/floating/eth-provider) - A universal Ethereum provider
- [Restore](https://github.com/floating/restore) - A predictable and observable state container for React apps

<h2>
  <h5 align="center">
    <br>
    <a href="https://frame.sh">Website</a> ⁃
    <a href="https://medium.com/@framehq">Blog</a> ⁃
    <a href="https://twitter.com/0xFrame">Twitter</a> ⁃
    <a href="https://discord.gg/UH7NGqY">Chat</a>
  </h5>
</h2>
