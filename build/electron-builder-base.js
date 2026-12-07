const config = {
  appId: 'sh.frame.app',
  productName: 'Frame',
  files: ['compiled', 'bundle', '!compiled/main/dev'],
  asarUnpack: [
    'compiled/main/crypt/frame_crypt_native.node',
    'compiled/main/api/frame_api_native.node'
  ]
}

module.exports = config
