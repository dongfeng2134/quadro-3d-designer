import { useState, useMemo } from 'react'
import * as THREE from 'three'
import type { Panel } from '../utils/types'
import { SCALE, CONNECTOR_SIZE } from '../utils/types'
import { useDesign } from '../store/designStore'

const NOTCH_RADIUS = CONNECTOR_SIZE * 0.5 * 10 * SCALE // 2.5cm in scene units
const NOTCH_SEGMENTS = 12

function createPanelShape(width: number, height: number, r: number): THREE.Shape {
  const shape = new THREE.Shape()
  // start after bottom-left notch
  shape.moveTo(r, 0)
  // bottom edge
  shape.lineTo(width - r, 0)
  // bottom-right notch
  shape.absarc(width, 0, r, Math.PI, Math.PI / 2, true)
  // right edge
  shape.lineTo(width, r)
  shape.lineTo(width, height - r)
  // top-right notch
  shape.absarc(width, height, r, -Math.PI / 2, -Math.PI, true)
  // top edge
  shape.lineTo(width - r, height)
  shape.lineTo(r, height)
  // top-left notch
  shape.absarc(0, height, r, 0, -Math.PI / 2, true)
  // left edge
  shape.lineTo(0, height - r)
  shape.lineTo(0, r)
  // bottom-left notch
  shape.absarc(0, 0, r, Math.PI / 2, 0, true)
  shape.closePath()
  return shape
}

export default function PanelMesh({ panel }: { panel: Panel }) {
  const { state, dispatch } = useDesign()
  const [hovered, setHovered] = useState(false)
  const isSelected = state.selectedId === panel.id

  const { geometry, position, quaternion } = useMemo(() => {
    const corners = panel.corners.map(
      c => new THREE.Vector3(c[0] * SCALE, c[1] * SCALE, c[2] * SCALE)
    )

    const edge1 = new THREE.Vector3().subVectors(corners[1], corners[0])
    const edge2 = new THREE.Vector3().subVectors(corners[3], corners[0])
    const normal = new THREE.Vector3().crossVectors(edge1, edge2).normalize()
    const offset = normal.clone().multiplyScalar(CONNECTOR_SIZE * 0.5 * 10 * SCALE)

    const origin = corners[0].clone().add(offset)
    const w = edge1.length()
    const h = edge2.length()

    const shape = createPanelShape(w, h, NOTCH_RADIUS)
    const geo = new THREE.ShapeGeometry(shape, NOTCH_SEGMENTS)

    // build rotation: align XY plane shape to the actual 3D orientation
    const xAxis = edge1.clone().normalize()
    const yAxis = edge2.clone().normalize()
    const mat = new THREE.Matrix4().makeBasis(xAxis, yAxis, normal)
    const quat = new THREE.Quaternion().setFromRotationMatrix(mat)

    return { geometry: geo, position: origin, quaternion: quat }
  }, [panel.corners])

  return (
    <mesh
      geometry={geometry}
      position={position}
      quaternion={quaternion}
      onClick={e => { e.stopPropagation(); dispatch({ type: 'SELECT', id: panel.id }) }}
      onPointerOver={e => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' }}
      onPointerOut={() => { setHovered(false); document.body.style.cursor = 'auto' }}
    >
      <meshStandardMaterial
        color={isSelected ? '#ffffff' : panel.color}
        emissive={isSelected ? panel.color : hovered ? '#ffffff' : '#000000'}
        emissiveIntensity={isSelected ? 0.3 : hovered ? 0.15 : 0}
        side={THREE.DoubleSide}
        transparent={false}
        opacity={1}
        metalness={0.1}
        roughness={0.6}
        polygonOffset
        polygonOffsetFactor={-1}
        polygonOffsetUnits={-1}
      />
    </mesh>
  )
}
