import { useState, useMemo } from 'react'
import * as THREE from 'three'
import { Html } from '@react-three/drei'
import { SCALE, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

export default function DeleteButton() {
  const { state, dispatch } = useDesign()
  const [hovered, setHovered] = useState(false)

  const position = useMemo(() => {
    if (!state.selectedId) return null

    const tube = state.design.tubes.find(t => t.id === state.selectedId)
    if (tube) {
      const end = computeTubeEndpoint(tube.position, tube.direction, tube.length + CONNECTOR_SIZE)
      return [
        (tube.position[0] + end[0]) * 0.5 * SCALE,
        (tube.position[1] + end[1]) * 0.5 * SCALE,
        (tube.position[2] + end[2]) * 0.5 * SCALE,
      ] as [number, number, number]
    }

    const panel = state.design.panels.find(p => p.id === state.selectedId)
    if (panel) {
      const center = panel.corners.reduce(
        (acc, c) => [acc[0] + c[0], acc[1] + c[1], acc[2] + c[2]] as [number, number, number],
        [0, 0, 0] as [number, number, number]
      )
      return [
        center[0] * 0.25 * SCALE,
        center[1] * 0.25 * SCALE,
        center[2] * 0.25 * SCALE,
      ] as [number, number, number]
    }

    return null
  }, [state.selectedId, state.design])

  if (!position) return null

  return (
    <group position={position}>
      <Html center distanceFactor={1.2} style={{ pointerEvents: 'auto' }}>
        <button
          onClick={() => dispatch({ type: 'DELETE_SELECTED' })}
          onPointerOver={() => setHovered(true)}
          onPointerOut={() => setHovered(false)}
          style={{
            background: hovered ? '#dc2626' : '#991b1b',
            border: 'none',
            color: 'white',
            borderRadius: '50%',
            width: 24,
            height: 24,
            fontSize: 14,
            lineHeight: '24px',
            cursor: 'pointer',
            boxShadow: '0 2px 8px rgba(0,0,0,0.5)',
            transition: 'background 0.15s',
          }}
        >
          ✕
        </button>
      </Html>
    </group>
  )
}
