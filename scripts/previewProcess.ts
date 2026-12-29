import { spawn } from 'node:child_process'
import { closeSync, mkdirSync, openSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

export interface PreviewProcessInfo {
  pid: number
  url: string
  file: string
  startedAt: number
}

export interface PreviewHttpState {
  active: boolean
  file: string
  revision: number
  updatedAt: number
  error: string | null
}

export interface RunningPreview {
  info: PreviewProcessInfo
  snapshot: PreviewHttpState
}

export interface BackgroundPreviewResult extends RunningPreview {
  reused: boolean
  replacedPrevious: boolean
}

const projectRoot = process.env.QUADRO_PROJECT_ROOT
  ? resolve(process.env.QUADRO_PROJECT_ROOT)
  : resolve(dirname(fileURLToPath(import.meta.url)), '..')
const cacheDir = resolve(projectRoot, 'node_modules', '.cache')
const stateFile = resolve(cacheDir, 'quadro-preview.json')
const logFile = resolve(cacheDir, 'quadro-preview.log')
const cliFile = resolve(projectRoot, 'scripts', 'quadro.ts')

const delay = (ms: number) => new Promise(resolveDelay => setTimeout(resolveDelay, ms))

function isProcessAlive(pid: number): boolean {
  try {
    process.kill(pid, 0)
    return true
  } catch {
    return false
  }
}

export function readPreviewProcessInfo(): PreviewProcessInfo | null {
  try {
    const value = JSON.parse(readFileSync(stateFile, 'utf8')) as Partial<PreviewProcessInfo>
    if (
      typeof value.pid !== 'number'
      || typeof value.url !== 'string'
      || typeof value.file !== 'string'
      || typeof value.startedAt !== 'number'
    ) return null
    return value as PreviewProcessInfo
  } catch {
    return null
  }
}

export function writePreviewProcessInfo(info: PreviewProcessInfo) {
  mkdirSync(cacheDir, { recursive: true })
  writeFileSync(stateFile, `${JSON.stringify(info, null, 2)}\n`)
}

export function clearPreviewProcessInfo(expectedPid?: number) {
  const current = readPreviewProcessInfo()
  if (expectedPid !== undefined && current?.pid !== expectedPid) return
  try {
    unlinkSync(stateFile)
  } catch { /* already gone */ }
}

async function fetchPreviewState(info: PreviewProcessInfo): Promise<PreviewHttpState | null> {
  try {
    const response = await fetch(new URL('/__quadro-preview/state', info.url), {
      signal: AbortSignal.timeout(1500),
    })
    if (!response.ok) return null
    const snapshot = await response.json() as PreviewHttpState
    if (!snapshot.active || resolve(snapshot.file) !== resolve(info.file)) return null
    return snapshot
  } catch {
    return null
  }
}

export async function inspectPreviewProcess(): Promise<RunningPreview | null> {
  const info = readPreviewProcessInfo()
  if (!info) return null
  const snapshot = await fetchPreviewState(info)
  if (snapshot) return { info, snapshot }
  if (!isProcessAlive(info.pid)) clearPreviewProcessInfo(info.pid)
  return null
}

export async function waitForPreviewRevision(
  file: string,
  minimumRevision: number,
  timeoutMs = 5000,
): Promise<RunningPreview | null> {
  const deadline = Date.now() + timeoutMs
  while (Date.now() < deadline) {
    const active = await inspectPreviewProcess()
    if (
      active
      && resolve(active.info.file) === resolve(file)
      && active.snapshot.revision >= minimumRevision
    ) return active
    await delay(60)
  }
  return null
}

function openWithSystem(url: string) {
  if (process.env.QUADRO_PREVIEW_NO_OPEN === '1') return
  const command = process.platform === 'win32'
    ? 'cmd.exe'
    : process.platform === 'darwin' ? 'open' : 'xdg-open'
  const args = process.platform === 'win32' ? ['/c', 'start', '', url] : [url]
  try {
    const opener = spawn(command, args, {
      detached: true,
      stdio: 'ignore',
      windowsHide: true,
    })
    opener.on('error', () => {})
    opener.unref()
  } catch {
    // The URL is always printed, so a missing system opener is non-fatal.
  }
}

export function openPreviewBrowser(url: string) {
  openWithSystem(url)
}

async function waitForPreview(pid: number, file: string, timeoutMs = 12000): Promise<RunningPreview | null> {
  const deadline = Date.now() + timeoutMs
  while (Date.now() < deadline) {
    const info = readPreviewProcessInfo()
    if (info?.pid === pid && resolve(info.file) === resolve(file)) {
      const snapshot = await fetchPreviewState(info)
      if (snapshot) return { info, snapshot }
    }
    if (!isProcessAlive(pid)) return null
    await delay(100)
  }
  return null
}

export async function launchBackgroundPreview(file: string): Promise<BackgroundPreviewResult> {
  const existing = await inspectPreviewProcess()
  let replacedPrevious = false
  if (existing && resolve(existing.info.file) !== resolve(file)) {
    await stopPreviewProcess()
    replacedPrevious = true
  } else if (existing) {
    openPreviewBrowser(existing.info.url)
    return { ...existing, reused: true, replacedPrevious: false }
  }

  mkdirSync(cacheDir, { recursive: true })
  const logFd = openSync(logFile, 'a')
  const child = spawn(
    process.execPath,
    ['--import', 'tsx', cliFile, 'preview-worker', resolve(file)],
    {
      cwd: projectRoot,
      detached: true,
      stdio: ['ignore', logFd, logFd],
      windowsHide: true,
      env: {
        ...process.env,
        QUADRO_PREVIEW_NO_OPEN: '1',
      },
    },
  )
  closeSync(logFd)
  if (!child.pid) throw new Error(`preview worker failed to start; see ${logFile}`)
  child.unref()

  const running = await waitForPreview(child.pid, file)
  if (!running) {
    try { process.kill(child.pid, 'SIGTERM') } catch { /* already stopped */ }
    clearPreviewProcessInfo(child.pid)
    throw new Error(`preview did not become ready; see ${logFile}`)
  }

  openPreviewBrowser(running.info.url)
  return { ...running, reused: false, replacedPrevious }
}

async function waitForExit(pid: number, timeoutMs = 3000): Promise<boolean> {
  const deadline = Date.now() + timeoutMs
  while (Date.now() < deadline) {
    if (!isProcessAlive(pid)) return true
    await delay(100)
  }
  return !isProcessAlive(pid)
}

export async function stopPreviewProcess(): Promise<{
  stopped: boolean
  running: boolean
  url?: string
  file?: string
}> {
  const active = await inspectPreviewProcess()
  if (!active) {
    const info = readPreviewProcessInfo()
    if (info && isProcessAlive(info.pid)) {
      throw new Error(`stored preview process ${info.pid} is alive but not responding; refusing to kill it`)
    }
    clearPreviewProcessInfo()
    return { stopped: false, running: false }
  }

  const { pid, url, file } = active.info
  process.kill(pid, 'SIGTERM')
  if (!await waitForExit(pid)) {
    process.kill(pid, 'SIGKILL')
    await waitForExit(pid, 1000)
  }
  clearPreviewProcessInfo(pid)
  return { stopped: true, running: false, url, file }
}
