// Build all N-API addons and copy them beside their compiled Electron modules.
const fs = require('fs')
const path = require('path')
const { spawnSync } = require('child_process')

const root = path.resolve(__dirname, '..')
const manifest = path.join(root, 'rust', 'Cargo.toml')
const targetDir = path.join(root, 'rust', 'target')
const required = process.env.FRAME_REQUIRE_RUST_NATIVE === '1'

// Each addon stays in its own crate and beside the Electron module that consumes it.
const addons = [
  {
    package: 'frame-crypt-native',
    binary: 'frame_crypt_native',
    outputDir: path.join(root, 'compiled', 'main', 'crypt')
  },
  {
    package: 'frame-api-native',
    binary: 'frame_api_native',
    outputDir: path.join(root, 'compiled', 'main', 'api')
  },
  {
    package: 'frame-request-native',
    binary: 'frame_request_native',
    outputDir: path.join(root, 'compiled', 'resources', 'domain', 'request')
  },
  {
    package: 'frame-signer-native',
    binary: 'frame_signer_native',
    outputDir: path.join(root, 'compiled', 'resources', 'domain', 'signer')
  },
  {
    package: 'frame-domain-native',
    binary: 'frame_domain_native',
    outputDir: path.join(root, 'compiled', 'resources', 'domain')
  }
]

function run(command, args) {
  const result = spawnSync(command, args, {
    cwd: root,
    stdio: 'inherit'
  })

  if (result.error) throw result.error
  if (result.status !== 0) {
    throw new Error(`${command} exited with status ${result.status}`)
  }
}

function cargoBuild(addon, target) {
  const args = [
    'build',
    '--manifest-path',
    manifest,
    '--package',
    addon.package,
    '--release'
  ]
  if (target) args.push('--target', target)
  run('cargo', args)
}

function nativeLibraryPath(addon, target) {
  const extension = process.platform === 'win32' ? 'dll' : process.platform === 'darwin' ? 'dylib' : 'so'
  const prefix = process.platform === 'win32' ? '' : 'lib'
  const fileName = `${prefix}${addon.binary}.${extension}`

  return target
    ? path.join(targetDir, target, 'release', fileName)
    : path.join(targetDir, 'release', fileName)
}

function outputFile(addon) {
  return path.join(addon.outputDir, `${addon.binary}.node`)
}

function build() {
  // Remove stale outputs first. A failed build must never leave an old addon
  // looking like the current Rust implementation was compiled successfully.
  for (const addon of addons) {
    fs.rmSync(outputFile(addon), { force: true })
    fs.mkdirSync(addon.outputDir, { recursive: true })
  }

  if (process.platform === 'darwin') {
    // The macOS installer contains both Intel and Apple Silicon applications.
    // Build both targets, then combine each N-API addon into a universal binary.
    const targets = ['x86_64-apple-darwin', 'aarch64-apple-darwin']

    for (const target of targets) {
      run('rustup', ['target', 'add', target])
      for (const addon of addons) cargoBuild(addon, target)
    }

    for (const addon of addons) {
      run('lipo', [
        '-create',
        nativeLibraryPath(addon, targets[0]),
        nativeLibraryPath(addon, targets[1]),
        '-output',
        outputFile(addon)
      ])
    }
  } else {
    for (const addon of addons) {
      cargoBuild(addon, null)
      fs.copyFileSync(nativeLibraryPath(addon, null), outputFile(addon))
    }
  }

  for (const addon of addons) {
    console.log(`[frame-rust] Built ${addon.package}: ${outputFile(addon)}`)
  }
}

try {
  build()
} catch (error) {
  // Remove every addon so the app consistently uses its JS fallbacks.
  for (const addon of addons) fs.rmSync(outputFile(addon), { force: true })

  if (required) {
    console.error('[frame-rust] Rust native addon build is required but failed.')
    console.error(error)
    process.exit(1)
  }

  console.warn('[frame-rust] Rust native addons unavailable; Electron will use JavaScript compatibility fallbacks.')
  console.warn(error.message)
}
