#!/usr/bin/env node
import { existsSync, mkdirSync, statSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const scriptsDir = dirname(fileURLToPath(import.meta.url))
const projectRoot = resolve(scriptsDir, '..')
const cacheDir = resolve(projectRoot, 'node_modules', '.cache')
const bundle = resolve(cacheDir, 'quadro-cli.bundle.mjs')
const sources = [
  resolve(projectRoot, 'scripts', 'quadro.ts'),
  resolve(projectRoot, 'scripts', 'previewProcess.ts'),
  resolve(projectRoot, 'src', 'utils', 'qdfParser.ts'),
  resolve(projectRoot, 'src', 'utils', 'designOperations.ts'),
  resolve(projectRoot, 'src', 'utils', 'types.ts'),
]

const newestSource = Math.max(...sources.map(source => statSync(source).mtimeMs))
const bundleIsFresh = existsSync(bundle) && statSync(bundle).mtimeMs >= newestSource

if (!bundleIsFresh) {
  mkdirSync(cacheDir, { recursive: true })
  const { build } = await import('esbuild')
  await build({
    entryPoints: [resolve(scriptsDir, 'quadro.ts')],
    outfile: bundle,
    bundle: true,
    platform: 'node',
    format: 'esm',
    target: 'node20',
    external: ['vite'],
    logLevel: 'silent',
  })
}

process.env.QUADRO_PROJECT_ROOT = projectRoot
await import(`${pathToFileURL(bundle).href}?mtime=${statSync(bundle).mtimeMs}`)
