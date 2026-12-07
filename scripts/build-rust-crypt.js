// Build the N-API addon and copy it beside the compiled Electron module.
const fs = require('fs')
const path = require('path')
const { spawnSync } = require('child_process')

const root = path.resolve(__dirname, '..')
const manifest = path.join(root, 'rust', 'Cargo.toml')
const targetDir = path.join(root, 'rust', 'target')
const outputDir = path.join(root, 'compiled', 'main', 'crypt')
const outputFile = path.join(outputDir, 'frame_crypt_native.node')
const required = process.env.FRAME_REQUIRE_RUST_NATIVE === '1'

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

function cargoBuild(target) {
  const args = ['build', '--manifest-path', manifest, '--package', 'frame-crypt-native', '--release']
  if (target) args.push('--target', target)
  run('cargo', args)
}

function nativeLibraryPath(target) {
  const platform = process.platform
  const fileName =
    platform === 'win32'
      ? 'frame_crypt_native.dll'
      : platform === 'darwin'
        ? 'libframe_crypt_native.dylib'
        : 'libframe_crypt_native.so'

  return target
    ? path.join(targetDir, target, 'release', fileName)
    : path.join(targetDir, 'release', fileName)
}

function build() {
  // Remove stale output first. A failed build must never leave an older addon
  // looking like the current Rust implementation was compiled successfully.
  fs.rmSync(outputFile, { force: true })
  fs.mkdirSync(outputDir, { recursive: true })

  if (process.platform === 'darwin') {
    // The macOS installer contains both Intel and Apple Silicon applications.
    // Ship one universal N-API binary so both Electron architectures can load it.
    const targets = ['x86_64-apple-darwin', 'aarch64-apple-darwin']

    for (const target of targets) {
      run('rustup', ['target', 'add', target])
      cargoBuild(target)
    }

    run('lipo', [
      '-create',
      nativeLibraryPath(targets[0]),
      nativeLibraryPath(targets[1]),
      '-output',
      outputFile
    ])
  } else {
    cargoBuild(null)
    fs.copyFileSync(nativeLibraryPath(null), outputFile)
  }

  console.log(`[frame-rust] Built native crypt addon: ${outputFile}`)
}

try {
  build()
} catch (error) {
  fs.rmSync(outputFile, { force: true })

  if (required) {
    console.error('[frame-rust] Rust native addon build is required but failed.')
    console.error(error)
    process.exit(1)
  }

  console.warn('[frame-rust] Rust native addon unavailable; Electron will use the JS compatibility fallback.')
  console.warn(error.message)
}
