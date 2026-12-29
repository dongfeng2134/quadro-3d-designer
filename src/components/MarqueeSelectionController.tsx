import { useEffect, useRef } from 'react'
import { useThree } from '@react-three/fiber'
import { useDesign } from '../store/designStore'
import { getSelectionCandidates } from '../utils/designOperations'
import { selectCandidatesInRect } from '../utils/marqueeSelection'
import { isTransformDragging } from './interactionState'

interface DragStart {
  pointerId: number
  x: number
  y: number
  additive: boolean
  pointerType: 'mouse' | 'touch'
}

interface SelectionRect {
  left: number
  top: number
  right: number
  bottom: number
}

const DRAG_THRESHOLD = 4

function rectFromPoints(start: DragStart, x: number, y: number): SelectionRect {
  return {
    left: Math.min(start.x, x),
    top: Math.min(start.y, y),
    right: Math.max(start.x, x),
    bottom: Math.max(start.y, y),
  }
}

export default function MarqueeSelectionController({ touchSelectionMode }: { touchSelectionMode: boolean }) {
  const { state, dispatch } = useDesign()
  const { camera, gl } = useThree()
  const designRef = useRef(state.design)

  useEffect(() => {
    designRef.current = state.design
  }, [state.design])

  useEffect(() => {
    const canvas = gl.domElement
    const overlay = document.createElement('div')
    overlay.dataset.quadroSelectionBox = 'true'
    Object.assign(overlay.style, {
      position: 'fixed',
      left: '0',
      top: '0',
      zIndex: '30',
      display: 'none',
      border: '1px solid #38bdf8',
      background: 'rgba(56, 189, 248, 0.14)',
      boxShadow: 'inset 0 0 0 1px rgba(255, 255, 255, 0.25)',
      pointerEvents: 'none',
    })
    document.body.appendChild(overlay)

    let drag: DragStart | null = null
    let dragging = false
    let suppressClick = false
    let previousCursor = ''
    let previousUserSelect = ''

    const updateOverlay = (rect: SelectionRect) => {
      overlay.style.display = 'block'
      overlay.style.transform = `translate(${rect.left}px, ${rect.top}px)`
      overlay.style.width = `${rect.right - rect.left}px`
      overlay.style.height = `${rect.bottom - rect.top}px`
    }

    const finishDrag = (cancelled: boolean) => {
      if (!drag) return
      const finished = drag
      const wasDragging = dragging
      const box = wasDragging ? overlay.getBoundingClientRect() : null
      drag = null
      dragging = false
      overlay.style.display = 'none'
      if (wasDragging) {
        document.body.style.cursor = previousCursor
        document.body.style.userSelect = previousUserSelect
      }

      if (!cancelled && box && box.width > 0 && box.height > 0) {
        const rect = {
          left: box.left,
          top: box.top,
          right: box.right,
          bottom: box.bottom,
        }
        suppressClick = true
        setTimeout(() => { suppressClick = false }, 0)

        const canvasRect = canvas.getBoundingClientRect()
        const selectedIds = selectCandidatesInRect(
          getSelectionCandidates(designRef.current),
          camera,
          canvasRect,
          rect,
        )
        dispatch({ type: 'SELECT_MANY', ids: selectedIds, additive: finished.additive })
      } else if (!cancelled && finished.pointerType === 'touch') {
        suppressClick = true
        setTimeout(() => { suppressClick = false }, 0)
      }
    }

    const onPointerDown = (event: PointerEvent) => {
      if (drag || isTransformDragging()) return
      const mouse = event.pointerType === 'mouse'
      const selectedTouch = event.pointerType === 'touch' && touchSelectionMode
      if (
        (!mouse && !selectedTouch)
        || event.button !== 0
        || !event.isPrimary
        || event.defaultPrevented
      ) return
      drag = {
        pointerId: event.pointerId,
        x: event.clientX,
        y: event.clientY,
        additive: selectedTouch || event.shiftKey || event.metaKey || event.ctrlKey,
        pointerType: selectedTouch ? 'touch' : 'mouse',
      }
      dragging = false
    }

    const onPointerMove = (event: PointerEvent) => {
      if (!drag || event.pointerId !== drag.pointerId) return
      if (isTransformDragging()) {
        finishDrag(true)
        return
      }
      if (drag.pointerType === 'mouse' && (event.buttons & 1) === 0) {
        finishDrag(true)
        return
      }
      if (!dragging && Math.hypot(event.clientX - drag.x, event.clientY - drag.y) < DRAG_THRESHOLD) return
      if (!dragging) {
        dragging = true
        previousCursor = document.body.style.cursor
        previousUserSelect = document.body.style.userSelect
        document.body.style.cursor = 'crosshair'
        document.body.style.userSelect = 'none'
      }
      event.preventDefault()
      updateOverlay(rectFromPoints(drag, event.clientX, event.clientY))
    }

    const onPointerUp = (event: PointerEvent) => {
      if (!drag || event.pointerId !== drag.pointerId) return
      if (isTransformDragging()) {
        finishDrag(true)
        return
      }
      if (dragging) updateOverlay(rectFromPoints(drag, event.clientX, event.clientY))
      finishDrag(false)
    }

    const onPointerCancel = (event: PointerEvent) => {
      if (drag?.pointerId === event.pointerId) finishDrag(true)
    }

    const onClickCapture = (event: MouseEvent) => {
      if (!suppressClick) return
      suppressClick = false
      event.preventDefault()
      event.stopImmediatePropagation()
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && drag) finishDrag(true)
    }

    canvas.addEventListener('pointerdown', onPointerDown)
    window.addEventListener('pointermove', onPointerMove, { passive: false })
    window.addEventListener('pointerup', onPointerUp)
    window.addEventListener('pointercancel', onPointerCancel)
    window.addEventListener('click', onClickCapture, true)
    window.addEventListener('keydown', onKeyDown)

    return () => {
      canvas.removeEventListener('pointerdown', onPointerDown)
      window.removeEventListener('pointermove', onPointerMove)
      window.removeEventListener('pointerup', onPointerUp)
      window.removeEventListener('pointercancel', onPointerCancel)
      window.removeEventListener('click', onClickCapture, true)
      window.removeEventListener('keydown', onKeyDown)
      overlay.remove()
      if (dragging) {
        document.body.style.cursor = previousCursor
        document.body.style.userSelect = previousUserSelect
      }
    }
  }, [camera, dispatch, gl, touchSelectionMode])

  return null
}
