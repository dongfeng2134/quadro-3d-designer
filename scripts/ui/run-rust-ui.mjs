import { spawn, spawnSync } from 'node:child_process'
import { createReadStream, existsSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const repoRoot = resolve(import.meta.dirname, '../..')
const dist = resolve(repoRoot, 'rust/quadro-web/dist')
const skipBuild = process.argv.includes('--no-build')

function run(command, args) {
  console.log(`[rust-ui] ${command} ${args.join(' ')}`)
  const result = spawnSync(command, args, {
    cwd: repoRoot,
    stdio: 'inherit',
  })
  if (result.error) throw result.error
  if (result.status !== 0) process.exit(result.status ?? 1)
}

function runAsync(command, args) {
  console.log(`[rust-ui] ${command} ${args.join(' ')}`)
  return new Promise((resolveRun, reject) => {
    const child = spawn(command, args, {
      cwd: repoRoot,
      stdio: 'inherit',
    })
    child.once('error', reject)
    child.once('exit', (code, signal) => {
      if (signal) reject(new Error(`child terminated by ${signal}`))
      else resolveRun(code ?? 1)
    })
  })
}

if (!skipBuild) {
  run(process.platform === 'win32' ? 'cargo.exe' : 'cargo', [
    'run',
    '--manifest-path',
    'rust/xtask/Cargo.toml',
    '--',
    'build',
  ])
}

const mime = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
}

const server = createServer((request, response) => {
  try {
    const pathname = decodeURIComponent(new URL(request.url, 'http://localhost').pathname)
    const relative = pathname === '/' ? 'index.html' : pathname.replace(/^\/+/, '')
    const path = resolve(dist, relative)
    if (path !== dist && !path.startsWith(`${dist}${sep}`)) {
      response.writeHead(403).end('forbidden')
      return
    }
    if (!existsSync(path) || !statSync(path).isFile()) {
      response.writeHead(404).end('not found')
      return
    }
    response.writeHead(200, {
      'content-type': mime[extname(path)] ?? 'application/octet-stream',
      'cache-control': 'no-store',
    })
    createReadStream(path).pipe(response)
  } catch (error) {
    response.writeHead(500).end(String(error))
  }
})

await new Promise((resolveListen, reject) => {
  server.once('error', reject)
  server.listen(0, '127.0.0.1', resolveListen)
})

const address = server.address()
if (!address || typeof address === 'string') throw new Error('static server has no port')
const url = `http://127.0.0.1:${address.port}`

const node = process.execPath
const suites = [
  ['scripts/ui/rust-ui-clicks.mjs', url],
  ['scripts/ui/rust-operations.mjs', url],
  ['scripts/ui/rust-interactions.mjs', url],
  ['scripts/ui/rust-touch.mjs', url],
  ['scripts/ui/rust-regressions.mjs', url],
  ['scripts/ui/rust-webgl.mjs', url],
  ['scripts/ui/rust-browsers.mjs', url],
  [
    'scripts/ui/ui-parity.mjs',
    'compare',
    '--url',
    url,
    '--baseline',
    'tests/ui/baseline',
    '--out',
    'tests/ui/actual-rust',
  ],
]

try {
  for (const [script, ...args] of suites) {
    const status = await runAsync(node, [resolve(repoRoot, script), ...args])
    if (status !== 0) process.exit(status)
  }
} finally {
  await new Promise(resolveClose => server.close(resolveClose))
}

console.log('[rust-ui] PASS')
