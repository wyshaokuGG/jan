import { readFile } from 'node:fs/promises'
import { createPrivateKey, sign } from 'node:crypto'

const [deviceId, privateKeyPath] = process.argv.slice(2)

if (!deviceId || !privateKeyPath) {
  console.error(
    'Usage: node scripts/issue-galaxy-activation.mjs <device-id> <private-key.pem>'
  )
  process.exitCode = 1
} else {
  const privateKey = createPrivateKey(await readFile(privateKeyPath))
  const message = Buffer.from(`jan-galaxy-activation-v1:${deviceId}`)
  const signature = sign(null, message, privateKey).toString('base64url')
  const encodedDeviceId = Buffer.from(deviceId).toString('base64url')
  console.log(`GALAXY1.${encodedDeviceId}.${signature}`)
}
