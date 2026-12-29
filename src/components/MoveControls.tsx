import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import * as THREE from 'three'
import { TransformControls } from '@react-three/drei'
import { useDesign } from '../store/designStore'
import { SCALE } from '../utils/types'
import type { Design } from '../utils/types'
import {
  getMoveClosureIds,
  getSelectionCenter,
  snapTranslationDelta,
  translateSelection,
  type Vector3Tuple,
} from '../utils/designOperations'
import { setTransformDragging } from './interactionState'
import { useTransformPreview } from '../store/transformPreview'

interface ActiveDrag {
  start: THREE.Vector3
  sourceDesign: Design
  selectedIds: string[]
  appliedQdf: Vector3Tuple
}

export default function MoveControls() {
  const { state, dispatch, preview } = useDesign()
  const { start: startPreview, update: updatePreview, finish: finishPreview } = useTransformPreview()
  const pivot = useMemo(() => new THREE.Object3D(), [])
  const dragRef = useRef<ActiveDrag | null>(null)
  const finishDragRef = useRef<() => void>(() => {})
  const altRef = useRef(false)
  const [dragging, setDragging] = useState(false)

  const center = useMemo(() => {
    if (preview || state.selectedIds.length < 2) return null
    return getSelectionCenter(state.design, state.selectedIds)
  }, [preview, state.design, state.selectedIds])

  const onPointerEnd = useCallback(() => finishDragRef.current(), [])

  useEffect(() => {
    finishDragRef.current = () => {
      const drag = dragRef.current
      if (!drag) return
      window.removeEventListener('pointerup', onPointerEnd, true)
      window.removeEventListener('pointercancel', onPointerEnd, true)
      setTransformDragging(false)
      dragRef.current = null
      if (drag.appliedQdf.some(value => value !== 0)) {
        const result = translateSelection(drag.sourceDesign, drag.selectedIds, drag.appliedQdf)
        if (result.design !== drag.sourceDesign) {
          dispatch({ type: 'COMMIT_DESIGN', design: result.design })
        }
      }
      finishPreview()
      setDragging(false)
    }
    return () => {
      window.removeEventListener('pointerup', onPointerEnd, true)
      window.removeEventListener('pointercancel', onPointerEnd, true)
      dragRef.current = null
      setTransformDragging(false)
    }
  }, [dispatch, finishPreview, onPointerEnd])

  // Keep the handle in sync after a completed drag, but leave it under
  // TransformControls' ownership while the pointer is down.
  useEffect(() => {
    if (dragging || !center) return
    pivot.position.set(center[0] * SCALE, center[1] * SCALE, center[2] * SCALE)
    pivot.updateMatrixWorld()
  }, [center, dragging, pivot])

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Alt') altRef.current = true
    }
    const onKeyUp = (event: KeyboardEvent) => {
      if (event.key === 'Alt') altRef.current = false
    }
    window.addEventListener('keydown', onKeyDown)
    window.addEventListener('keyup', onKeyUp)
    return () => {
      window.removeEventListener('keydown', onKeyDown)
      window.removeEventListener('keyup', onKeyUp)
      finishPreview()
    }
  }, [finishPreview])

  if (!center) return null

  const handleMouseDown = () => {
    setTransformDragging(true)
    const selectedIds = [...state.selectedIds]
    startPreview(getMoveClosureIds(state.design, selectedIds))
    dragRef.current = {
      start: pivot.position.clone(),
      sourceDesign: state.design,
      selectedIds,
      appliedQdf: [0, 0, 0],
    }
    window.addEventListener('pointerup', onPointerEnd, { capture: true, once: true })
    window.addEventListener('pointercancel', onPointerEnd, { capture: true, once: true })
    setDragging(true)
  }

  const handleObjectChange = () => {
    const drag = dragRef.current
    if (!drag) return

    const rawQdf: Vector3Tuple = [
      Math.round((pivot.position.x - drag.start.x) / SCALE),
      Math.round((pivot.position.y - drag.start.y) / SCALE),
      Math.round((pivot.position.z - drag.start.z) / SCALE),
    ]
    const targetQdf = snapTranslationDelta(rawQdf, altRef.current)
    if (targetQdf.every((value, index) => value === drag.appliedQdf[index])) return
    drag.appliedQdf = targetQdf
    updatePreview(targetQdf)
  }

  return (
    <>
      <primitive object={pivot} />
      <TransformControls
        object={pivot}
        mode="translate"
        size={0.6}
        space="world"
        onMouseDown={handleMouseDown}
        onObjectChange={handleObjectChange}
        onMouseUp={onPointerEnd}
      />
    </>
  )
}
