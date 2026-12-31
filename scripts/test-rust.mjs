import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const repoRoot = resolve(import.meta.dirname, '..')

function run(args) {
  console.log(`[rust-test] ${args.join(' ')}`)
  const result = spawnSync(process.platform === 'win32' ? 'cargo.exe' : 'cargo', args, {
    cwd: repoRoot,
    stdio: 'inherit',
  })
  if (result.error) throw result.error
  if (result.status !== 0) process.exit(result.status ?? 1)
}

for (const crate of [
  'rust/quadro-core',
  'rust/quadro-domain',
  'rust/quadro-engine',
  'rust/quadro-web',
  'rust/quadro-cli',
  'rust/xtask',
]) {
  run(['fmt', '--manifest-path', `${crate}/Cargo.toml`, '--', '--check'])
}

run([
  'clippy',
  '--manifest-path',
  'rust/quadro-web/Cargo.toml',
  '--target',
  'wasm32-unknown-unknown',
  '--all-targets',
  '--',
  '-D',
  'warnings',
])

for (const crate of [
  'rust/quadro-core',
  'rust/quadro-domain',
  'rust/quadro-engine',
  'rust/quadro-cli',
  'rust/xtask',
]) {
  run([
    'clippy',
    '--manifest-path',
    `${crate}/Cargo.toml`,
    '--all-targets',
    '--',
    '-D',
    'warnings',
  ])
}

for (const crate of [
  'rust/quadro-core',
  'rust/quadro-domain',
  'rust/quadro-engine',
  'rust/quadro-web',
  'rust/quadro-cli',
]) {
  const args = ['test', '--manifest-path', `${crate}/Cargo.toml`]
  if (crate === 'rust/quadro-web') args.push('--lib')
  run(args)
}

console.log('[rust-test] PASS')
