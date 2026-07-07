import { useState, useMemo } from 'react'
import * as THREE from 'three'
import type { Bridge } from '../utils/types'
import { SCALE, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

const PLANKS = 9          // planks across the gap
const PLANK_GAP = 0.004   // space between planks
const SAG = 0.12          // max dip (scene units, ~12cm)
const THICK = 0.006

/**
 * Hanging bridge: a deck of planks slung between two parallel tubes, sagging
 * down in the middle like a rope bridge / hammock.
 */
export default function BridgeMesh({ bridge }: { bridge: Bridge }) {
  const { state, dispatch } = useDesign()
  const [hovered, setHovered] = useState(false)
  const isSelected = state.selectedIds.includes(bridge.id)

  const tubeA = state.design.tubes.find(t => t.id === bridge.tubeAId)
  const tubeB = state.design.tubes.find(t => t.id === bridge.tubeBId)

  const data = useMemo(() => {
    if (!tubeA || !tubeB) return null
    const s = SCALE
    const a1 = new THREE.Vector3(...tubeA.position).multiplyScalar(s)
    const a2 = new THREE.Vector3(...computeTubeEndpoint(tubeA.position, tubeA.direction, tubeA.length + CONNECTOR_SIZE)).multiplyScalar(s)
    const b1raw = new THREE.Vector3(...tubeB.position).multiplyScalar(s)
    const b2raw = new THREE.Vector3(...computeTubeEndpoint(tubeB.position, tubeB.direction, tubeB.length + CONNECTOR_SIZE)).multiplyScalar(s)
    // pair endpoints so the deck doesn't twist: b1 should be the end nearer a1
    const [b1, b2] = a1.distanceTo(b1raw) <= a1.distanceTo(b2raw) ? [b1raw, b2raw] : [b2raw, b1raw]

    const along = new THREE.Vector3().subVectors(a2, a1)          // tube direction
    const length = along.length()
    const alongDir = along.clone().normalize()

    // plank dimensions
    const plankLen = length                                       // planks run along the tubes
    const gapVec = new THREE.Vector3()                            // A→B at a given along-position (constant for parallel tubes)
    const midA = a1.clone().add(a2).multiplyScalar(0.5)
    const midB = b1.clone().add(b2).multiplyScalar(0.5)
    gapVec.subVectors(midB, midA)
    const gap = gapVec.length()
    const acrossDir = gapVec.clone().normalize()
    const plankW = (gap - PLANKS * PLANK_GAP) / PLANKS

    const planks = [] as { pos: [number, number, number]; quat: [number, number, number, number] }[]
    for (let i = 0; i < PLANKS; i++) {
      const v = (i + 0.5) / PLANKS                                // 0..1 across the gap
      const base = midA.clone().addScaledVector(gapVec, v)
      const dip = SAG * 4 * v * (1 - v)                           // parabola: 0 at edges, max mid
      base.y -= dip
      // basis: X = along tube (length), Z = across the gap (width), Y = normal (thickness)
      const xAxis = alongDir.clone()
      const zAxis = acrossDir.clone()
      zAxis.addScaledVector(xAxis, -zAxis.dot(xAxis)).normalize()  // orthonormalize
      const yAxis = new THREE.Vector3().crossVectors(zAxis, xAxis).normalize()
      const m = new THREE.Matrix4().makeBasis(xAxis, yAxis, zAxis)
      const q = new THREE.Quaternion().setFromRotationMatrix(m)
      planks.push({ pos: [base.x, base.y, base.z], quat: [q.x, q.y, q.z, q.w] })
    }

    // side ropes: catenary curves along each tube edge following the sag
    const ropeFor = (edgeA: THREE.Vector3, edgeB: THREE.Vector3) => {
      const pts: THREE.Vector3[] = []
      for (let i = 0; i <= 16; i++) {
        const v = i / 16
        const p = edgeA.clone().lerp(edgeB, v)
        p.y -= SAG * 4 * v * (1 - v)
        pts.push(p)
      }
      return new THREE.CatmullRomCurve3(pts)
    }
    const rope1 = ropeFor(a1, b1)
    const rope2 = ropeFor(a2, b2)

    return { planks, plankLen, plankW, rope1, rope2 }
  }, [tubeA, tubeB])

  if (!data) return null

  const pointerHandlers = {
    onClick: (e: { stopPropagation: () => void; shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean }) => {
      e.stopPropagation()
      dispatch({ type: 'SELECT', id: bridge.id, additive: !!(e.shiftKey || e.metaKey || e.ctrlKey) })
    },
    onPointerOver: (e: { stopPropagation: () => void }) => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' },
    onPointerOut: () => { setHovered(false); document.body.style.cursor = 'auto' },
  }

  const color = isSelected ? '#ffffff' : bridge.color
  const emissive = isSelected ? bridge.color : hovered ? '#ffffff' : '#000000'
  const ei = isSelected ? 0.3 : hovered ? 0.15 : 0

  return (
    <group {...pointerHandlers}>
      {data.planks.map((pl, i) => (
        <mesh key={i} position={pl.pos} quaternion={pl.quat}>
          <boxGeometry args={[data.plankLen, THICK, data.plankW]} />
          <meshStandardMaterial color={color} emissive={emissive} emissiveIntensity={ei} metalness={0.1} roughness={0.8} />
        </mesh>
      ))}
      {[data.rope1, data.rope2].map((curve, i) => (
        <mesh key={`r${i}`}>
          <tubeGeometry args={[curve, 16, 0.004, 6, false]} />
          <meshStandardMaterial color="#3a2a1a" roughness={0.9} />
        </mesh>
      ))}
    </group>
  )
}
