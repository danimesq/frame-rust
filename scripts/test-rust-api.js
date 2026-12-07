// Load the API addon directly so this test cannot pass through the JS fallback.
const assert = require('assert')
const path = require('path')

const addonPath = path.resolve(__dirname, '../compiled/main/api/frame_api_native.node')
const nativeApi = require(addonPath)

const validFixtures = [
  '{"id":7,"jsonrpc":"2.0","method":"eth_getBalance","params":["0xc93452A74e596e81E4f73Ca1AcFF532089AD4c62"]}',
  '{"id":"12","jsonrpc":"2.0","method":"eth_chainId","params":{"asset":{"address":"0x912a"}}}',
  '{"id":0,"jsonrpc":"legacy","method":"","params":[]}',
  '{"id":1,"jsonrpc":"2.0","method":"eth_chainId"}',
  '{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":false}',
  '{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":0}',
  '{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":""}'
]

const invalidFixtures = [
  '{"id":null,"jsonrpc":"2.0","method":"eth_chainId","params":[]}',
  '{"id":true,"jsonrpc":"2.0","method":"eth_chainId","params":[]}',
  '{"id":1,"jsonrpc":2,"method":"eth_chainId","params":[]}',
  '{"id":1,"jsonrpc":"2.0","method":{},"params":[]}',
  '{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":"params"}',
  '{"id":1,"jsonrpc":"2.0","method":"eth_chainId","params":1}',
  '["eth_chainId"]',
  'null'
]

for (const fixture of validFixtures) {
  assert.strictEqual(nativeApi.validatePayload(fixture), 1, `Expected valid payload: ${fixture}`)
}

for (const fixture of invalidFixtures) {
  assert.strictEqual(nativeApi.validatePayload(fixture), 0, `Expected invalid payload: ${fixture}`)
}

assert.strictEqual(nativeApi.validatePayload('{'), -1, 'JSON parse errors must be distinguishable from invalid payloads')

console.log('[frame-rust] Native JSON-RPC compatibility checks passed.')
