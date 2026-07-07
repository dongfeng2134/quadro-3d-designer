import { useMemo, useState } from 'react'
import * as THREE from 'three'
import type { Corner } from '../utils/types'
import { SCALE } from '../utils/types'
import { useDesign } from '../store/designStore'

const RADIUS = 0.025

/**
 * The 45° connector piece: a short black stub linking the joint (an existing
 * connector) to the socket (a new connector that tubes attach to at 45°).
 */
export default function CornerMesh({ corner }: { corner: Corner }) {
  const { state, dispatch } = useDesign()
  const [hovered, setHovered] = useState(false)
  const isSelected = state.selectedIds.includes(corner.id)
  const isHighlighted = state.highlightedIds.includes(corner.id)

  const { midpoint, euler, length } = useMemo(() => {
    const a = new THREE.Vector3(corner.jointPos[0], corner.jointPos[1], corner.jointPos[2]).multiplyScalar(SCALE)
    const b = new THREE.Vector3(corner.socketPos[0], corner.socketPos[1], corner.socketPos[2]).multiplyScalar(SCALE)
    const mid = a.clone().add(b).multiplyScalar(0.5)
    const dir = b.clone().sub(a)
    const len = dir.length()
    dir.normalize()
    const quat = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir)
    const e = new THREE.Euler().setFromQuaternion(quat)
    return {
      midpoint: [mid.x, mid.y, mid.z] as [number, number, number],
      euler: [e.x, e.y, e.z] as [number, number, number],
      length: len,
    }
  }, [corner.jointPos, corner.socketPos])

  return (
    <mesh
      position={midpoint}
      rotation={euler}
      onClick={e => { e.stopPropagation(); dispatch({ type: 'SELECT', id: corner.id, additive: !!(e.shiftKey || e.metaKey || e.ctrlKey) }) }}
      onPointerOver={e => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' }}
      onPointerOut={() => { setHovered(false); document.body.style.cursor = 'auto' }}
    >
      <cylinderGeometry args={[RADIUS, RADIUS, length, 16]} />
      <meshStandardMaterial
        color={isSelected ? '#66bbff' : isHighlighted ? '#f59e0b' : '#222222'}
        emissive={isSelected ? '#66bbff' : isHighlighted ? '#f59e0b' : hovered ? '#ffffff' : '#000000'}
        emissiveIntensity={isSelected ? 0.5 : isHighlighted ? 0.75 : hovered ? 0.3 : 0}
        metalness={0.4}
        roughness={0.4}
      />
    </mesh>
  )
}
