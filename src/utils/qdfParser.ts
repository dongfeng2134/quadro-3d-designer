import type { Design, Tube, Connector } from './types'
import { COLOR_MAP } from './types'

let idCounter = 0
const nextId = (prefix: string) => `${prefix}_${idCounter++}`

/**
 * Format a number as a valid QDF literal.
 * QDF uses Fortran-style floats: integers get a trailing dot ("200."),
 * fractional values use a plain decimal ("2.167421"). Appending "." to an
 * already-decimal value (e.g. "282.84.") produces malformed output that the
 * standard QUADRO software cannot parse.
 */
function fmtNum(n: number): string {
  if (!Number.isFinite(n)) return '0.'
  if (Number.isInteger(n)) return `${n}.`
  // round to 6 decimals, strip trailing zeros
  return n.toFixed(6).replace(/0+$/, '').replace(/\.$/, '.0')
}

function parseVector(parts: string[]): { direction: [number, number, number, number]; position: [number, number, number] } {
  const nums = parts.map(s => parseFloat(s.replace(/[{}]/g, '')))
  return {
    direction: [nums[0], nums[1], nums[2], nums[3]],
    position: [nums[4], nums[5], nums[6]],
  }
}

export function parseQDF(text: string): Design {
  idCounter = 0
  const tubes: Tube[] = []
  const connectors: Connector[] = []

  for (const line of text.split('\n')) {
    const trimmed = line.trim()

    if (trimmed.startsWith('tube2{')) {
      const content = trimmed.slice(6, -1)
      const braceStart = content.indexOf('{')
      const braceEnd = content.indexOf('}')
      const colorId = parseInt(content.slice(0, braceStart).replace(',', '').trim())
      const vecStr = content.slice(braceStart + 1, braceEnd)
      const vecParts = vecStr.split(',').map(s => s.trim())
      const { direction, position } = parseVector(vecParts)
      const rest = content.slice(braceEnd + 1).split(',').map(s => s.trim()).filter(Boolean)
      const visible = parseInt(rest[0]) === 1
      const rawLength = parseFloat(rest[1])
      const length = rawLength > 100 ? rawLength / 10 : rawLength

      tubes.push({
        id: nextId('t'),
        colorId,
        color: COLOR_MAP[colorId] || 'red',
        position,
        direction,
        length,
        visible,
      })
    } else if (trimmed.startsWith('connector3{')) {
      const content = trimmed.slice(11, -1)
      const braceStart = content.indexOf('{')
      const braceEnd = content.indexOf('}')
      const type = parseInt(content.slice(0, braceStart).replace(',', '').trim())
      const vecStr = content.slice(braceStart + 1, braceEnd)
      const vecParts = vecStr.split(',').map(s => s.trim())
      const { direction, position } = parseVector(vecParts)
      const rest = content.slice(braceEnd + 1).split(',').map(s => s.trim()).filter(Boolean)

      connectors.push({
        id: nextId('c'),
        type,
        position,
        direction,
        visible: parseInt(rest[0]) === 1,
        id1: parseInt(rest[2]),
        id2: parseInt(rest[3]),
        bitmask: parseInt(rest[4]),
      })
    }
  }

  return { tubes, connectors, panels: [], slides: [], corners: [], bridges: [] }
}

const QDF_HEADER = [
  '0, 0;',
  'material3{1,"black", 1, 1.,1.,1., 0.,0.,1.,7.5, 0.,0.,0.,7.5, "", 0}',
  'material3{2,"red", 1, 1.,0.,0., 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, "", 0}',
  'material3{3,"green", 1, 0.,0.5,0.1, 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, "", 0}',
  'material3{4,"blue", 1, 0.,0.,1., 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, "", 0}',
  'material3{5,"yellow", 1, 1.,1.,0., 0.5,1.,1.,7.5, 0.3,0.,0.,7.5, "", 0}',
  'material3{6,"red", 2, 1.,0.,0., 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, "", 0}',
  'material3{7,"green", 2, 0.,0.5,0.1, 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, "", 0}',
  'material3{8,"blue", 2, 0.,0.,1., 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, "", 0}',
  'material3{9,"yellow", 2, 1.,1.,0., 0.6,0.5,0.5,7.5, 0.6,0.5,0.5,7.5, "", 0}',
  'camera2{680, 99, 0, 0, 0, 0, 0, 0, 55, 10, 55, 0, 151, 328, 13, 27, 108, 3000, 10, 10, 2.167421, 12.680383, 0, 1.000000, 1.000000}',
]

export interface QDFExportResult {
  text: string
  skipped: number // tubes that can't be represented in standard QDF (curved)
}

/**
 * Export the design to standard QDF. Only straight tubes and connectors are
 * part of the QDF spec — curved tubes are skipped (reported via `skipped`),
 * and panels/slides are not representable at all. Use JSON export to preserve
 * the full design.
 */
export function designToQDFResult(design: Design): QDFExportResult {
  const lines = [...QDF_HEADER]
  let skipped = 0

  for (const t of design.tubes) {
    if (t.curved) { skipped++; continue } // half-circle tubes have no QDF representation
    const d = t.direction, p = t.position
    const len = t.length * 10
    const vec = [d[0], d[1], d[2], d[3], p[0], p[1], p[2]].map(fmtNum).join(', ')
    lines.push(`tube2{${t.colorId}, {${vec}}, 1, ${fmtNum(len)}, 0., 0}`)
  }

  for (const c of design.connectors) {
    const d = c.direction, p = c.position
    const vec = [d[0], d[1], d[2], d[3], p[0], p[1], p[2]].map(fmtNum).join(', ')
    lines.push(`connector3{${c.type}, {${vec}}, 1, 0, ${c.id1}, ${c.id2}, ${c.bitmask}, 0}`)
  }

  return { text: lines.join('\n'), skipped }
}

export function designToQDF(design: Design): string {
  return designToQDFResult(design).text
}

