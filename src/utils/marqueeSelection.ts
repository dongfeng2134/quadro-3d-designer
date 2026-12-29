import { Vector3, type Camera } from 'three'
import type { SelectionCandidate, Vector3Tuple } from './designOperations'
import { SCALE } from './types'

export interface ScreenRect {
  left: number
  top: number
  right: number
  bottom: number
}

export interface ScreenViewport {
  left: number
  top: number
  width: number
  height: number
}

export function projectSelectionPoints(
  points: Vector3Tuple[],
  camera: Camera,
  viewport: ScreenViewport,
): ScreenRect | null {
  camera.updateMatrixWorld()
  const projectable = camera as Camera & { updateProjectionMatrix?: () => void }
  projectable.updateProjectionMatrix?.()
  let minX = Infinity
  let minY = Infinity
  let maxX = -Infinity
  let maxY = -Infinity

  for (const point of points) {
    const projected = new Vector3(
      point[0] * SCALE,
      point[1] * SCALE,
      point[2] * SCALE,
    ).project(camera)
    if (projected.z < -1 || projected.z > 1) continue
    const x = viewport.left + (projected.x + 1) * viewport.width / 2
    const y = viewport.top + (1 - projected.y) * viewport.height / 2
    minX = Math.min(minX, x)
    maxX = Math.max(maxX, x)
    minY = Math.min(minY, y)
    maxY = Math.max(maxY, y)
  }

  return Number.isFinite(minX) ? { left: minX, top: minY, right: maxX, bottom: maxY } : null
}

export function rectsIntersect(a: ScreenRect, b: ScreenRect): boolean {
  return a.right >= b.left && a.left <= b.right && a.bottom >= b.top && a.top <= b.bottom
}

export function selectCandidatesInRect(
  candidates: SelectionCandidate[],
  camera: Camera,
  viewport: ScreenViewport,
  selection: ScreenRect,
): string[] {
  return candidates
    .filter(candidate => {
      const bounds = projectSelectionPoints(candidate.points, camera, viewport)
      return bounds !== null && rectsIntersect(bounds, selection)
    })
    .map(candidate => candidate.id)
}
