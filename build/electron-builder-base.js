const config = {
  appId: 'sh.frame.app',
  productName: 'Frame',
  files: ['compiled', 'bundle', '!compiled/main/dev'],
  asarUnpack: [
    'compiled/main/crypt/frame_crypt_native.node',
    'compiled/main/api/frame_api_native.node',
    'compiled/resources/domain/request/frame_request_native.node',
    'compiled/resources/domain/signer/frame_signer_native.node',
    'compiled/resources/domain/frame_domain_native.node'
  ]
}

module.exports = config
