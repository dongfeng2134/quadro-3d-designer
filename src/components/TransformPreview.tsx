import { useCallback, useContext, useMemo, useState, type ReactNode } from 'react'
import { SCALE } from '../utils/types'
import type { Vector3Tuple } from '../utils/designOperations'
import {
  TransformPreviewContext,
  ZERO_OFFSET,
  type PreviewState,
} from '../store/transformPreview'

export function TransformPreviewProvider({ children }: { children: ReactNode }) {
  const [preview, setPreview] = useState<PreviewState | null>(null)
  const start = useCallback((ids: Iterable<string>) => {
    setPreview({ ids: new Set(ids), offsetQdf: ZERO_OFFSET })
  }, [])
  const update = useCallback((offsetQdf: Vector3Tuple) => {
    setPreview(current => current ? { ...current, offsetQdf } : current)
  }, [])
  const finish = useCallback(() => setPreview(null), [])
  const value = useMemo(
    () => ({ preview, start, update, finish }),
    [finish, preview, start, update],
  )
  return (
    <TransformPreviewContext.Provider value={value}>
      {children}
    </TransformPreviewContext.Provider>
  )
}

export function PreviewTransformGroup({ id, children }: { id: string; children: ReactNode }) {
  const { preview } = useContext(TransformPreviewContext)
  const offset = preview?.ids.has(id) ? preview.offsetQdf : ZERO_OFFSET
  return (
    <group position={[offset[0] * SCALE, offset[1] * SCALE, offset[2] * SCALE]}>
      {children}
    </group>
  )
}
