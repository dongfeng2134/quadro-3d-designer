#!/usr/bin/env node
import { readFileSync, writeFileSync } from 'node:fs'
import { extname, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import { parseQDF } from '../src/utils/qdfParser.ts'
import { hasObject, translateSelection, type Vector3Tuple } from '../src/utils/designOperations.ts'
import type { Design } from '../src/utils/types.ts'
import {
  clearPreviewProcessInfo,
  inspectPreviewProcess,
  launchBackgroundPreview,
  openPreviewBrowser,
  stopPreviewProcess,
  waitForPreviewRevision,
  writePreviewProcessInfo,
} from './previewProcess.ts'

const HELP = `QUADRO Designer CLI

Usage:
  pnpm quadro inspect <design.json|design.qdf> [--brief]
  pnpm quadro move <design.json|design.qdf> --ids <id,id> --by <x,y,z> [--out <file.json> | --in-place] [--preview]
  pnpm quadro add-tube <design.json|design.qdf> --id <id> --from <x,y,z> --axis <+X|-X|+Y|-Y|+Z|-Z> --length <cm> --color <red|green|blue|yellow> [--out <file.json> | --in-place] [--preview]
  pnpm quadro delete <design.json|design.qdf> --ids <id,id> [--out <file.json> | --in-place]
  pnpm quadro delete-connectors <design.json|design.qdf> --ids <id,id> [--out <file.json> | --in-place]
  pnpm quadro apply <design.json|design.qdf> --operations '<json>' [--out <file.json> | --in-place] [--preview]
  pnpm quadro preview <design.json|design.qdf> [--background]
  pnpm quadro preview --status
  pnpm quadro preview --stop

Commands:
  inspect   Print object IDs, relationships, and part counts as JSON.
  move      Move selected assemblies by a delta in centimeters and emit Design JSON.
  add-tube  Add one tube between two existing connectors and emit Design JSON.
  delete    Delete explicitly selected objects and emit Design JSON.
  delete-connectors
            Delete explicitly selected connectors and emit Design JSON.
  apply     Apply multiple move operations in memory, then write and preview once.
  preview   Start a read-only local browser view that reloads when the file changes.
            --background detaches it so the preview survives the starting shell.
            --status checks the detached/foreground preview; --stop terminates it.

Notes:
  - Selecting any frame part moves its whole connected assembly.
  - Multiple selected assemblies move together by the same delta.
  - --preview starts/reuses the browser view and waits for the written revision.
  - --brief reduces inspect output for faster Agent lookups.
  - "move" always emits JSON so panels, slides, corners, and bridges are not lost.
  - "preview" opens the default browser and watches the input file until stopped.
  - "preview" is read-only; browser changes are disabled.
  - Without --out, Design JSON is written to stdout.`

function exitWithError(message: string): never {
  console.error(`quadro: ${message}`)
  process.exit(1)
}

function readVector(value: string | undefined, label: string): Vector3Tuple {
  if (!value) exitWithError(`missing ${label} (expected x,y,z)`)
  const parts = value.split(',').map(part => Number(part.trim()))
  if (parts.length !== 3 || !parts.every(Number.isFinite)) {
    exitWithError(`${label} must contain three finite numbers in x,y,z order`)
  }
  return [parts[0], parts[1], parts[2]]
}

function readAxis(value: string | undefined): [number, number, number, number] {
  if (!value) exitWithError('missing --axis (expected +X, -X, +Y, -Y, +Z, or -Z)')
  const axes: Record<string, [number, number, number, number]> = {
    '+X': [4, 0, 0, 0],
    '-X': [-4, 0, 0, 0],
    '+Y': [0, 4, 0, 0],
    '-Y': [0, -4, 0, 0],
    '+Z': [0, 0, 4, 0],
    '-Z': [0, 0, -4, 0],
  }
  const axis = axes[value.toUpperCase()]
  if (!axis) exitWithError('--axis must be +X, -X, +Y, -Y, +Z, or -Z')
  return axis
}

function readTubeColor(value: string | undefined): { color: 'red' | 'green' | 'blue' | 'yellow'; colorId: number } {
  const colors = {
    red: 2,
    green: 3,
    blue: 4,
    yellow: 5,
  } as const
  const color = value?.toLowerCase() as keyof typeof colors | undefined
  if (!color || !(color in colors)) {
    exitWithError('--color must be red, green, blue, or yellow')
  }
  return { color, colorId: colors[color] }
}

function normalizeDesign(value: unknown): Design {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    exitWithError('file does not contain a Design object')
  }
  const candidate = value as Record<string, unknown>
  const fields = ['tubes', 'connectors', 'panels', 'slides', 'corners', 'bridges'] as const
  const normalized: Record<string, unknown[]> = {}

  for (const field of fields) {
    const items = candidate[field] ?? []
    if (!Array.isArray(items)) exitWithError(`Design.${field} must be an array`)
    for (const item of items) {
      if (!item || typeof item !== 'object' || typeof (item as { id?: unknown }).id !== 'string') {
        exitWithError(`every item in Design.${field} must have a string id`)
      }
    }
    normalized[field] = items
  }
  return normalized as unknown as Design
}

function loadDesign(file: string): { design: Design; format: 'json' | 'qdf' } {
  let text: string
  try {
    text = readFileSync(file, 'utf8')
  } catch (error) {
    exitWithError(`cannot read "${file}": ${error instanceof Error ? error.message : String(error)}`)
  }

  const format = extname(file).toLowerCase() === '.json' || text.trimStart().startsWith('{')
    ? 'json'
    : 'qdf'
  try {
    return {
      design: normalizeDesign(format === 'json' ? JSON.parse(text) : parseQDF(text)),
      format,
    }
  } catch (error) {
    exitWithError(`cannot parse "${file}" as ${format.toUpperCase()}: ${error instanceof Error ? error.message : String(error)}`)
  }
}

function parseIds(value: string | undefined): string[] {
  if (!value) exitWithError('missing --ids (comma-separated object IDs)')
  const ids = [...new Set(value.split(',').map(id => id.trim()).filter(Boolean))]
  if (ids.length === 0) exitWithError('--ids must contain at least one object ID')
  return ids
}

function designCounts(design: Design) {
  return {
    tubes: design.tubes.length,
    connectors: design.connectors.length,
    panels: design.panels.length,
    slides: design.slides.length,
    corners: design.corners.length,
    bridges: design.bridges.length,
  }
}

function runInspect(file: string, brief: boolean) {
  const { design, format } = loadDesign(file)
  const counts = designCounts(design)
  if (brief) {
    const average = (points: [number, number, number][]) => {
      const total = points.reduce<[number, number, number]>(
        (sum, point) => [sum[0] + point[0], sum[1] + point[1], sum[2] + point[2]],
        [0, 0, 0],
      )
      return total.map(value => value / points.length)
    }
    const output = {
      file: resolve(file),
      format,
      counts,
      tubes: design.tubes.map(tube => ({
        id: tube.id,
        color: tube.color,
        lengthCm: tube.length,
        position: tube.position,
      })),
      connectors: design.connectors.map(connector => ({
        id: connector.id,
        position: connector.position,
      })),
      panels: design.panels.map(panel => ({
        id: panel.id,
        material: panel.material ?? 'solid',
        center: average(panel.corners),
      })),
      slides: design.slides.map(slide => ({
        id: slide.id,
        topTubeId: slide.topTubeId,
        handleTubeId: slide.handleTubeId,
      })),
      corners: design.corners.map(corner => ({
        id: corner.id,
        position: average([corner.jointPos, corner.socketPos]),
      })),
      bridges: design.bridges.map(bridge => ({
        id: bridge.id,
        tubeAId: bridge.tubeAId,
        tubeBId: bridge.tubeBId,
      })),
    }
    process.stdout.write(`${JSON.stringify(output)}\n`)
    return
  }
  const output = {
    file: resolve(file),
    format,
    counts,
    tubes: design.tubes.map(tube => ({
      id: tube.id,
      color: tube.color,
      lengthCm: tube.length,
      position: tube.position,
      direction: tube.direction,
      curved: !!tube.curved,
    })),
    connectors: design.connectors.map(connector => ({
      id: connector.id,
      position: connector.position,
    })),
    panels: design.panels.map(panel => ({
      id: panel.id,
      corners: panel.corners,
      material: panel.material ?? 'solid',
    })),
    slides: design.slides.map(slide => ({
      id: slide.id,
      topTubeId: slide.topTubeId,
      handleTubeId: slide.handleTubeId,
    })),
    corners: design.corners.map(corner => ({
      id: corner.id,
      jointPos: corner.jointPos,
      socketPos: corner.socketPos,
    })),
    bridges: design.bridges.map(bridge => ({
      id: bridge.id,
      tubeAId: bridge.tubeAId,
      tubeBId: bridge.tubeBId,
    })),
  }
  process.stdout.write(`${JSON.stringify(output, null, 2)}\n`)
}

interface MoveOperation {
  ids: string[]
  deltaCm: Vector3Tuple
}

function parseMoveOperations(value: string | undefined): MoveOperation[] {
  if (!value) exitWithError('missing --operations JSON array')
  let parsed: unknown
  try {
    parsed = JSON.parse(value)
  } catch (error) {
    exitWithError(`--operations is not valid JSON: ${error instanceof Error ? error.message : String(error)}`)
  }
  if (!Array.isArray(parsed) || parsed.length === 0) {
    exitWithError('--operations must be a non-empty JSON array')
  }
  return parsed.map((entry, index): MoveOperation => {
    if (!entry || typeof entry !== 'object') {
      exitWithError(`operation ${index} must be an object`)
    }
    const candidate = entry as { ids?: unknown; by?: unknown }
    if (
      !Array.isArray(candidate.ids)
      || candidate.ids.length === 0
      || !candidate.ids.every(id => typeof id === 'string' && id.length > 0)
    ) {
      exitWithError(`operation ${index}.ids must be a non-empty string array`)
    }
    if (
      !Array.isArray(candidate.by)
      || candidate.by.length !== 3
      || !candidate.by.every(value => typeof value === 'number' && Number.isFinite(value))
    ) {
      exitWithError(`operation ${index}.by must contain three finite numbers in x,y,z order`)
    }
    return {
      ids: [...new Set(candidate.ids as string[])],
      deltaCm: [...candidate.by] as Vector3Tuple,
    }
  })
}

async function runMutations(
  file: string,
  operations: MoveOperation[],
  out: string | undefined,
  inPlace: boolean,
  preview: boolean,
) {
  const { design, format } = loadDesign(file)
  if (out && extname(out).toLowerCase() === '.qdf') {
    exitWithError('--out must be JSON; QDF export drops panels, slides, corners, and bridges')
  }
  if (inPlace && format !== 'json') {
    exitWithError('--in-place requires Design JSON; use --out to create a JSON working file')
  }

  const outputPath = inPlace ? resolve(file) : out ? resolve(out) : null
  if (!outputPath) {
    if (preview) exitWithError('--preview requires --out or --in-place')
  }

  let nextDesign = design
  const movedIds = new Set<string>()
  const operationResults = []
  for (const operation of operations) {
    const missing = operation.ids.filter(id => !hasObject(nextDesign, id))
    if (missing.length > 0) exitWithError(`unknown object ID(s): ${missing.join(', ')}`)
    const deltaQdf: Vector3Tuple = [
      operation.deltaCm[0] * 10,
      operation.deltaCm[1] * 10,
      operation.deltaCm[2] * 10,
    ]
    const result = translateSelection(nextDesign, operation.ids, deltaQdf)
    nextDesign = result.design
    for (const id of result.movedIds) movedIds.add(id)
    operationResults.push({
      selectedIds: operation.ids,
      movedIds: result.movedIds,
      deltaCm: operation.deltaCm,
    })
  }

  const outputText = `${JSON.stringify(nextDesign, null, 2)}\n`
  if (!outputPath) {
    process.stdout.write(outputText)
    return
  }

  const beforePreview = preview ? await inspectPreviewProcess() : null
  const previewMatchesTarget = !!beforePreview
    && resolve(beforePreview.info.file) === outputPath
  try {
    writeFileSync(outputPath, outputText)
  } catch (error) {
    exitWithError(`cannot write "${outputPath}": ${error instanceof Error ? error.message : String(error)}`)
  }

  let previewResult: Record<string, unknown> | undefined
  if (preview) {
    if (previewMatchesTarget) {
      const observed = await waitForPreviewRevision(
        outputPath,
        beforePreview.snapshot.revision + 1,
      )
      if (!observed) {
        exitWithError(
          `file was updated at "${outputPath}", but preview did not observe a new revision; run preview --status`,
        )
      }
      previewResult = {
        running: true,
        pid: observed.info.pid,
        url: observed.info.url,
        file: observed.info.file,
        revision: observed.snapshot.revision,
        updatedAt: observed.snapshot.updatedAt,
        reused: true,
        synchronized: true,
      }
    } else {
      const started = await launchBackgroundPreview(outputPath)
      previewResult = {
        running: true,
        pid: started.info.pid,
        url: started.info.url,
        file: started.info.file,
        revision: started.snapshot.revision,
        updatedAt: started.snapshot.updatedAt,
        reused: started.reused,
        replacedPrevious: started.replacedPrevious,
        synchronized: true,
      }
    }
  }

  const single = operations.length === 1 ? operations[0] : null
  process.stdout.write(`${JSON.stringify({
    file: outputPath,
    selectedIds: single?.ids,
    movedIds: [...movedIds],
    deltaCm: single?.deltaCm,
    operations: operations.length > 1 ? operationResults : undefined,
    inPlace,
    counts: designCounts(nextDesign),
    preview: previewResult,
  }, null, 2)}\n`)
}

async function runMove(
  file: string,
  ids: string[],
  deltaCm: Vector3Tuple,
  out: string | undefined,
  inPlace: boolean,
  preview: boolean,
) {
  await runMutations(file, [{ ids, deltaCm }], out, inPlace, preview)
}

async function runAddTube(
  file: string,
  id: string,
  from: Vector3Tuple,
  axis: [number, number, number, number],
  lengthCm: number,
  tubeColor: { color: 'red' | 'green' | 'blue' | 'yellow'; colorId: number },
  out: string | undefined,
  inPlace: boolean,
  preview: boolean,
) {
  const { design, format } = loadDesign(file)
  if (hasObject(design, id)) exitWithError(`object ID already exists: ${id}`)
  if (![15, 25, 35].includes(lengthCm)) exitWithError('--length must be 15, 25, or 35')
  if (out && extname(out).toLowerCase() === '.qdf') {
    exitWithError('--out must be JSON; QDF export drops panels, slides, corners, and bridges')
  }
  if (inPlace && format !== 'json') {
    exitWithError('--in-place requires Design JSON; use --out to create a JSON working file')
  }

  const magnitude = Math.hypot(axis[0], axis[1], axis[2])
  const span = (lengthCm + 5) * 10
  const far = from.map((value, index) => Math.round(value + axis[index] / magnitude * span))
  const pointKey = (point: number[]) => point.map(value => Math.round(value)).join(',')
  const connectorPoints = new Set(design.connectors.map(connector => pointKey(connector.position)))
  const startKey = pointKey(from)
  const endKey = pointKey(far)
  if (!connectorPoints.has(startKey) || !connectorPoints.has(endKey)) {
    exitWithError(`tube endpoints require connectors at ${startKey} and ${endKey}`)
  }

  const nextDesign: Design = {
    ...design,
    tubes: [
      ...design.tubes,
      {
        id,
        colorId: tubeColor.colorId,
        color: tubeColor.color,
        position: from,
        direction: axis,
        length: lengthCm,
        visible: true,
      },
    ],
  }
  const outputText = `${JSON.stringify(nextDesign, null, 2)}\n`
  const outputPath = inPlace ? resolve(file) : out ? resolve(out) : null
  if (!outputPath) {
    if (preview) exitWithError('--preview requires --out or --in-place')
    process.stdout.write(outputText)
    return
  }

  const beforePreview = preview ? await inspectPreviewProcess() : null
  const previewMatchesTarget = !!beforePreview
    && resolve(beforePreview.info.file) === outputPath
  try {
    writeFileSync(outputPath, outputText)
  } catch (error) {
    exitWithError(`cannot write "${outputPath}": ${error instanceof Error ? error.message : String(error)}`)
  }

  let previewResult: Record<string, unknown> | undefined
  if (preview) {
    if (previewMatchesTarget) {
      const observed = await waitForPreviewRevision(
        outputPath,
        beforePreview.snapshot.revision + 1,
      )
      if (!observed) {
        exitWithError(
          `file was updated at "${outputPath}", but preview did not observe a new revision; run preview --status`,
        )
      }
      previewResult = {
        running: true,
        pid: observed.info.pid,
        url: observed.info.url,
        file: observed.info.file,
        revision: observed.snapshot.revision,
        updatedAt: observed.snapshot.updatedAt,
        reused: true,
        synchronized: true,
      }
    } else {
      const started = await launchBackgroundPreview(outputPath)
      previewResult = {
        running: true,
        pid: started.info.pid,
        url: started.info.url,
        file: started.info.file,
        revision: started.snapshot.revision,
        updatedAt: started.snapshot.updatedAt,
        reused: started.reused,
        replacedPrevious: started.replacedPrevious,
        synchronized: true,
      }
    }
  }

  process.stdout.write(`${JSON.stringify({
    file: outputPath,
    addedId: id,
    inPlace,
    counts: designCounts(nextDesign),
    preview: previewResult,
  }, null, 2)}\n`)
}

function runDeleteObjects(
  file: string,
  ids: string[],
  out: string | undefined,
  inPlace: boolean,
) {
  const { design, format } = loadDesign(file)
  const missing = ids.filter(id => !hasObject(design, id))
  if (missing.length > 0) exitWithError(`unknown object ID(s): ${missing.join(',')}`)
  if (out && extname(out).toLowerCase() === '.qdf') {
    exitWithError('--out must be JSON; QDF export drops panels, slides, corners, and bridges')
  }
  if (inPlace && format !== 'json') {
    exitWithError('--in-place requires Design JSON; use --out to create a JSON working file')
  }

  const deleteIds = new Set(ids)
  const filter = <T extends { id: string }>(items: T[]) => items.filter(item => !deleteIds.has(item.id))
  const nextDesign = {
    tubes: filter(design.tubes),
    connectors: filter(design.connectors),
    panels: filter(design.panels),
    slides: filter(design.slides),
    corners: filter(design.corners),
    bridges: filter(design.bridges),
  }
  const outputText = `${JSON.stringify(nextDesign, null, 2)}\n`
  const outputPath = inPlace ? resolve(file) : out ? resolve(out) : null
  if (!outputPath) {
    process.stdout.write(outputText)
    return
  }

  try {
    writeFileSync(outputPath, outputText)
  } catch (error) {
    exitWithError(`cannot write "${outputPath}": ${error instanceof Error ? error.message : String(error)}`)
  }
  process.stdout.write(`${JSON.stringify({
    file: outputPath,
    deletedIds: ids,
    inPlace,
    counts: designCounts(nextDesign),
  }, null, 2)}\n`)
}

function runDeleteConnectors(
  file: string,
  ids: string[],
  out: string | undefined,
  inPlace: boolean,
) {
  const { design, format } = loadDesign(file)
  const connectorIds = new Set(design.connectors.map(connector => connector.id))
  const missing = ids.filter(id => !connectorIds.has(id))
  if (missing.length > 0) exitWithError(`unknown connector ID(s): ${missing.join(',')}`)
  if (out && extname(out).toLowerCase() === '.qdf') {
    exitWithError('--out must be JSON; QDF export drops panels, slides, corners, and bridges')
  }
  if (inPlace && format !== 'json') {
    exitWithError('--in-place requires Design JSON; use --out to create a JSON working file')
  }

  const deleteIds = new Set(ids)
  const nextDesign = {
    ...design,
    connectors: design.connectors.filter(connector => !deleteIds.has(connector.id)),
  }
  const outputText = `${JSON.stringify(nextDesign, null, 2)}\n`
  const outputPath = inPlace ? resolve(file) : out ? resolve(out) : null
  if (!outputPath) {
    process.stdout.write(outputText)
    return
  }

  try {
    writeFileSync(outputPath, outputText)
  } catch (error) {
    exitWithError(`cannot write "${outputPath}": ${error instanceof Error ? error.message : String(error)}`)
  }
  process.stdout.write(`${JSON.stringify({
    file: outputPath,
    deletedIds: ids,
    inPlace,
    counts: designCounts(nextDesign),
  }, null, 2)}\n`)
}

async function runPreviewServer(file: string) {
  loadDesign(file)
  const absolutePath = resolve(file)
  process.env.QUADRO_PREVIEW_FILE = absolutePath

  const { createServer } = await import('vite')
  const server = await createServer({
    server: {
      host: '127.0.0.1',
    },
  })
  try {
    await server.listen()
  } catch (error) {
    await server.close()
    exitWithError(`cannot start preview: ${error instanceof Error ? error.message : String(error)}`)
  }

  const localUrl = server.resolvedUrls?.local[0] ?? 'http://127.0.0.1:5173/'
  const previewUrl = new URL('/?preview=1', localUrl).href
  writePreviewProcessInfo({
    pid: process.pid,
    url: previewUrl,
    file: absolutePath,
    startedAt: Date.now(),
  })
  if (process.env.QUADRO_PREVIEW_NO_OPEN !== '1') openPreviewBrowser(previewUrl)
  console.log(`QUADRO read-only preview: ${previewUrl}`)
  console.log(`Watching: ${absolutePath}`)
  console.log(`PID: ${process.pid}`)

  let closing = false
  const close = async () => {
    if (closing) return
    closing = true
    clearPreviewProcessInfo(process.pid)
    const closingServer = server.close()
    server.httpServer?.closeAllConnections()
    await closingServer
    process.exit(0)
  }
  process.once('SIGINT', () => void close())
  process.once('SIGTERM', () => void close())
  server.httpServer?.once('close', () => clearPreviewProcessInfo(process.pid))
}

async function runPreview(file: string, background: boolean) {
  const absolutePath = resolve(file)
  loadDesign(absolutePath)

  if (background) {
    const result = await launchBackgroundPreview(absolutePath)
    process.stdout.write(`${JSON.stringify({
      running: true,
      background: true,
      reused: result.reused,
      replacedPrevious: result.replacedPrevious,
      pid: result.info.pid,
      url: result.info.url,
      file: result.info.file,
      revision: result.snapshot.revision,
    }, null, 2)}\n`)
    return
  }

  const existing = await inspectPreviewProcess()
  if (existing) {
    if (resolve(existing.info.file) !== absolutePath) {
      exitWithError(`another preview is active for "${existing.info.file}"; run preview --stop first`)
    }
    if (process.env.QUADRO_PREVIEW_NO_OPEN !== '1') openPreviewBrowser(existing.info.url)
    process.stdout.write(`${JSON.stringify({
      running: true,
      background: false,
      reused: true,
      pid: existing.info.pid,
      url: existing.info.url,
      file: existing.info.file,
      revision: existing.snapshot.revision,
    }, null, 2)}\n`)
    return
  }

  await runPreviewServer(absolutePath)
}

async function runPreviewStatus() {
  const active = await inspectPreviewProcess()
  process.stdout.write(`${JSON.stringify(active ? {
    running: true,
    pid: active.info.pid,
    url: active.info.url,
    file: active.info.file,
    startedAt: active.info.startedAt,
    revision: active.snapshot.revision,
    error: active.snapshot.error,
  } : { running: false }, null, 2)}\n`)
}

async function runPreviewStop() {
  const result = await stopPreviewProcess()
  process.stdout.write(`${JSON.stringify(result, null, 2)}\n`)
}

const { values, positionals } = parseArgs({
  args: process.argv.slice(2),
  allowPositionals: true,
  options: {
    id: { type: 'string' },
    ids: { type: 'string' },
    by: { type: 'string' },
    from: { type: 'string' },
    axis: { type: 'string' },
    length: { type: 'string' },
    color: { type: 'string' },
    out: { type: 'string' },
    operations: { type: 'string' },
    brief: { type: 'boolean' },
    preview: { type: 'boolean' },
    'in-place': { type: 'boolean' },
    background: { type: 'boolean' },
    status: { type: 'boolean' },
    stop: { type: 'boolean' },
    help: { type: 'boolean', short: 'h' },
  },
})

const [command, file, ...extra] = positionals
if (values.help || command === 'help' || !command) {
  console.log(HELP)
  process.exit(0)
}

if (command === 'preview' && (values.status || values.stop)) {
  if (file) exitWithError('preview --status/--stop does not accept an input file')
  if (values.status && values.stop) exitWithError('use either --status or --stop, not both')
  if (values.status) await runPreviewStatus()
  else await runPreviewStop()
} else {
  if (!file) exitWithError(`${command} requires an input file`)
  if (extra.length > 0) exitWithError(`unexpected argument(s): ${extra.join(' ')}`)
}

if (command === 'preview-worker') {
  await runPreviewServer(resolve(file))
} else if (command === 'inspect') {
  runInspect(file, values.brief ?? false)
} else if (command === 'move') {
  if (values.out && values['in-place']) exitWithError('use either --out or --in-place, not both')
  const ids = parseIds(values.ids)
  const deltaCm = readVector(values.by, '--by')
  await runMove(file, ids, deltaCm, values.out, values['in-place'] ?? false, values.preview ?? false)
} else if (command === 'add-tube') {
  if (values.out && values['in-place']) exitWithError('use either --out or --in-place, not both')
  if (!values.id) exitWithError('missing --id')
  if (!values.length) exitWithError('missing --length')
  await runAddTube(
    file,
    values.id,
    readVector(values.from, '--from'),
    readAxis(values.axis),
    Number(values.length),
    readTubeColor(values.color),
    values.out,
    values['in-place'] ?? false,
    values.preview ?? false,
  )
} else if (command === 'delete') {
  if (values.out && values['in-place']) exitWithError('use either --out or --in-place, not both')
  runDeleteObjects(file, parseIds(values.ids), values.out, values['in-place'] ?? false)
} else if (command === 'delete-connectors') {
  if (values.out && values['in-place']) exitWithError('use either --out or --in-place, not both')
  runDeleteConnectors(file, parseIds(values.ids), values.out, values['in-place'] ?? false)
} else if (command === 'apply') {
  if (values.out && values['in-place']) exitWithError('use either --out or --in-place, not both')
  const operations = parseMoveOperations(values.operations)
  await runMutations(file, operations, values.out, values['in-place'] ?? false, values.preview ?? false)
} else if (command === 'preview') {
  if (!values.status && !values.stop) await runPreview(file, values.background ?? false)
} else if (command !== 'preview-worker') {
  exitWithError(`unknown command "${command}"`)
}
