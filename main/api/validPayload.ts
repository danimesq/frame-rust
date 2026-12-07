import log from 'electron-log'

// Load the native validator in production. The second path lets Jest exercise
// the compiled addon while importing the original TypeScript source.
function loadRustApi() {
  const candidates = ['./frame_api_native.node', '../../compiled/main/api/frame_api_native.node']

  for (const candidate of candidates) {
    try {
      return require(candidate)
    } catch (error: any) {
      // Missing or unloadable native addons must not prevent Electron from starting.
      if (!['MODULE_NOT_FOUND', 'ERR_DLOPEN_FAILED'].includes(error?.code)) {
        throw error
      }
    }
  }

  return undefined
}

const rustApi = loadRustApi()

const has = (value: any) => value !== null && value !== undefined

// Keep this implementation as the compatibility fallback for machines without
// the native addon and for JSON syntax accepted by JavaScript but not serde_json.
function validateLegacyPayload<T extends JSONRPCRequestPayload>(payload: T): T | false {
  if (has(payload.id) && has(payload.method)) {
    if (!payload.params) payload.params = []

    return (
      !!(
        (typeof payload.id === 'number' || typeof payload.id === 'string') &&
        typeof payload.jsonrpc === 'string' &&
        typeof payload.method === 'string' &&
        (Array.isArray(payload.params) || typeof payload.params === 'object')
      ) && payload
    )
  }

  return false
}

export default function <T extends JSONRPCRequestPayload>(data: string): T | false {
  try {
    // Parse with JavaScript first to preserve its exact returned values and
    // coercion behavior. Rust validates the same source text independently.
    const payload = (JSON.parse(data) as T) || {}

    if (rustApi && typeof data === 'string') {
      let status = -1

      try {
        status = rustApi.validatePayload(data)
      } catch (error) {
        // A native failure is non-fatal: the legacy implementation remains authoritative.
        log.warn('Rust JSON-RPC validator failed; using JavaScript fallback: ', error)
      }

      if (status === 1) {
        if (!payload.params) payload.params = []
        return payload
      }

      if (status === 0) return false

      // Status -1 means serde_json could not parse this input. JavaScript has
      // already parsed it, so use the original validator for full compatibility.
    }

    return validateLegacyPayload(payload)
  } catch (e) {
    log.info('Error parsing payload: ', data, e)
  }

  return false
}
