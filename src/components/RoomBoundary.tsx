import { SCALE } from '../utils/types'
import { useDesign } from '../store/designStore'

export default function RoomBoundary() {
  const { state } = useDesign()
  if (!state.showRoom) return null

  const [w, h, d] = state.roomSize
  const sx = w * 10 * SCALE
  const sy = h * 10 * SCALE
  const sz = d * 10 * SCALE

  return (
    <mesh position={[0, sy / 2, 0]}>
      <boxGeometry args={[sx, sy, sz]} />
      <meshStandardMaterial color="#6699cc" transparent opacity={0.08} side={2} />
    </mesh>
  )
}
