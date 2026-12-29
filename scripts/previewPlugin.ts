import { readFileSync, watch } from 'node:fs'
import { basename, dirname, extname, resolve } from 'node:path'
import type { ServerResponse } from 'node:http'
import type { Plugin } from 'vite'
import type { Design } from '../src/utils/types.ts'
import { parseQDF } from '../src/utils/qdfParser.ts'

interface PreviewSnapshot {
  active: true
  file: string
  revision: number
  updatedAt: number
  design: Design | null
  error: string | null
}

function normalizeDesign(value: unknown): Design {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw new Error('file does not contain a Design object')
  }
  const candidate = value as Record<string, unknown>
  const fields = ['tubes', 'connectors', 'panels', 'slides', 'corners', 'bridges'] as const
  const normalized: Record<string, unknown[]> = {}
  for (const field of fields) {
    const items = candidate[field] ?? []
    if (!Array.isArray(items)) throw new Error(`Design.${field} must be an array`)
    normalized[field] = items
  }
  return normalized as unknown as Design
}

function readDesign(file: string): Design {
  const text = readFileSync(file, 'utf8')
  if (!text.trim()) throw new Error('file is empty')
  const isJson = extname(file).toLowerCase() === '.json' || text.trimStart().startsWith('{')
  return normalizeDesign(isJson ? JSON.parse(text) : parseQDF(text))
}

function snapshotFor(file: string, revision: number): PreviewSnapshot {
  try {
    return {
      active: true,
      file,
      revision,
      updatedAt: Date.now(),
      design: readDesign(file),
      error: null,
    }
  } catch (error) {
    return {
      active: true,
      file,
      revision,
      updatedAt: Date.now(),
      design: null,
      error: error instanceof Error ? error.message : String(error),
    }
  }
}

export function quadroPreviewPlugin(filePath: string | undefined): Plugin {
  if (!filePath) return { name: 'quadro-live-preview' }

  const file = resolve(filePath)
  return {
    name: 'quadro-live-preview',
    apply: 'serve',
    configureServer(server) {
      let snapshot = snapshotFor(file, 0)
      const clients = new Set<ServerResponse>()

      const broadcast = () => {
        const event = `data: ${JSON.stringify(snapshot)}\n\n`
        for (const client of clients) {
          if (client.destroyed || client.writableEnded) {
            clients.delete(client)
            continue
          }
          client.write(event)
        }
      }

      server.middlewares.use((req, res, next) => {
        const pathname = new URL(req.url ?? '/', 'http://localhost').pathname
        if (pathname !== '/__quadro-preview/state' && pathname !== '/__quadro-preview/events') {
          next()
          return
        }
        if (req.method !== 'GET') {
          res.statusCode = 405
          res.setHeader('Allow', 'GET')
          res.end('Method Not Allowed')
          return
        }
        if (pathname === '/__quadro-preview/state') {
          res.statusCode = 200
          res.setHeader('Content-Type', 'application/json; charset=utf-8')
          res.setHeader('Cache-Control', 'no-store')
          res.end(JSON.stringify(snapshot))
          return
        }

        res.statusCode = 200
        res.setHeader('Content-Type', 'text/event-stream; charset=utf-8')
        res.setHeader('Cache-Control', 'no-cache, no-transform')
        res.setHeader('Connection', 'keep-alive')
        res.flushHeaders()
        res.write(`data: ${JSON.stringify(snapshot)}\n\n`)
        clients.add(res)
        req.on('close', () => clients.delete(res))
      })

      let refreshTimer: NodeJS.Timeout | undefined
      const refresh = () => {
        snapshot = snapshotFor(file, snapshot.revision + 1)
        if (snapshot.error) server.config.logger.warn(`[quadro-preview] ${snapshot.error}`)
        broadcast()
      }
      const watcher = watch(dirname(file), { persistent: true }, (_event, changedPath) => {
        if (changedPath && changedPath.toString() !== basename(file)) return
        if (refreshTimer) clearTimeout(refreshTimer)
        refreshTimer = setTimeout(refresh, 50)
      })

      server.httpServer?.once('close', () => {
        if (refreshTimer) clearTimeout(refreshTimer)
        watcher.close()
        for (const client of clients) client.end()
        clients.clear()
      })
    },
  }
}
