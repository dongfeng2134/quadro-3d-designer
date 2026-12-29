import { createContext, useContext } from 'react'
import type { Vector3Tuple } from '../utils/designOperations'

export interface PreviewState {
  ids: Set<string>
  offsetQdf: Vector3Tuple
}

export interface TransformPreviewContextValue {
  preview: PreviewState | null
  start: (ids: Iterable<string>) => void
  update: (offsetQdf: Vector3Tuple) => void
  finish: () => void
}

export const ZERO_OFFSET: Vector3Tuple = [0, 0, 0]

export const TransformPreviewContext = createContext<TransformPreviewContextValue>({
  preview: null,
  start: () => {},
  update: () => {},
  finish: () => {},
})

export function useTransformPreview() {
  return useContext(TransformPreviewContext)
}
