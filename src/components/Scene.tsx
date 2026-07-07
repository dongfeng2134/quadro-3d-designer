import { useRef, useCallback, useMemo, useEffect, Suspense } from 'react'
import * as THREE from 'three'
import { Canvas } from '@react-three/fiber'
import { OrbitControls, Grid, GizmoHelper, GizmoViewport, Environment } from '@react-three/drei'
import TubeMesh from './Tube'
import ConnectorMesh from './Connector'
import DeleteButton from './DeleteButton'
import PanelMesh from './Panel'
import SlideMesh from './Slide'
import CornerMesh from './Corner'
import BridgeMesh from './Bridge'
import SafeBoundary from './SafeBoundary'
import { useDesign } from '../store/designStore'
import { SCALE, tubeFarConnector } from '../utils/types'

function Controls({ controlsRef }: { controlsRef: React.RefObject<any> }) {
  return <OrbitControls ref={controlsRef} makeDefault enableDamping dampingFactor={0.1} />
}

export default function Scene() {
  const { state, dispatch } = useDesign()
  const canvasRef = useRef<HTMLDivElement>(null)
  const controlsRef = useRef<any>(null)

  const selectedPos = useMemo(() => {
    if (!state.selectedId) return null
    const tube = state.design.tubes.find(t => t.id === state.selectedId)
    if (tube) {
      const end = tubeFarConnector(tube)
      return new THREE.Vector3(
        (tube.position[0] + end[0]) * 0.5 * SCALE,
        (tube.position[1] + end[1]) * 0.5 * SCALE,
        (tube.position[2] + end[2]) * 0.5 * SCALE,
      )
    }
    const conn = state.design.connectors.find(c => c.id === state.selectedId)
    if (conn) {
      return new THREE.Vector3(conn.position[0] * SCALE, conn.position[1] * SCALE, conn.position[2] * SCALE)
    }
    const panel = state.design.panels.find(p => p.id === state.selectedId)
    if (panel) {
      const c = panel.corners
      return new THREE.Vector3(
        (c[0][0] + c[1][0] + c[2][0] + c[3][0]) * 0.25 * SCALE,
        (c[0][1] + c[1][1] + c[2][1] + c[3][1]) * 0.25 * SCALE,
        (c[0][2] + c[1][2] + c[2][2] + c[3][2]) * 0.25 * SCALE,
      )
    }
    return null
  }, [state.selectedId, state.design])

  const handleSetPivot = useCallback(() => {
    if (controlsRef.current && selectedPos) {
      controlsRef.current.target.copy(selectedPos)
      controlsRef.current.update()
    }
  }, [selectedPos])

  // One fixed zoom step — used by both the +/- buttons and one wheel notch.
  const ZOOM_FACTOR = 0.93
  const zoomStep = useCallback((inward: boolean) => {
    const controls = controlsRef.current
    if (!controls) return
    const cam = controls.object as THREE.PerspectiveCamera
    const target = controls.target as THREE.Vector3
    const offset = cam.position.clone().sub(target)
    let dist = offset.length() * (inward ? ZOOM_FACTOR : 1 / ZOOM_FACTOR)
    const min = controls.minDistance || 0.05
    const max = controls.maxDistance || Infinity
    dist = Math.max(min, Math.min(max, dist))
    offset.setLength(dist)
    cam.position.copy(target).add(offset)
    controls.update()
  }, [])

  // Take over the wheel. Many devices fire several 'wheel' events per physical
  // notch (smooth scroll), so accumulate the (deltaMode-normalized) delta and
  // emit one step per NOTCH worth of scrolling — independent of device.
  useEffect(() => {
    const el = canvasRef.current
    if (!el) return
    const NOTCH = 100 // ~one mouse-wheel notch in pixels
    let accum = 0
    const onWheel = (e: WheelEvent) => {
      e.preventDefault()
      e.stopPropagation()
      let d = e.deltaY
      if (e.deltaMode === 1) d *= 16        // lines → px
      else if (e.deltaMode === 2) d *= 100  // pages → px
      accum += d
      while (Math.abs(accum) >= NOTCH) {
        zoomStep(accum < 0)
        accum -= Math.sign(accum) * NOTCH
      }
    }
    el.addEventListener('wheel', onWheel, { passive: false, capture: true })
    return () => el.removeEventListener('wheel', onWheel, { capture: true } as EventListenerOptions)
  }, [zoomStep])

  const handleZoom = (inward: boolean) => zoomStep(inward)

  return (
    <div className="order-1 md:order-2 flex-1 min-h-0 min-w-0 relative" ref={canvasRef}>
      <Canvas
        camera={{ position: [2, 1.5, 2], fov: 50 }}
        onPointerMissed={() => dispatch({ type: 'SELECT', id: null })}
      >
        <color attach="background" args={['#e8e8ec']} />
        <ambientLight intensity={0.6} />
        <SafeBoundary>
          <Suspense fallback={null}>
            <Environment preset="city" background={false} />
          </Suspense>
        </SafeBoundary>
        <directionalLight position={[5, 8, 5]} intensity={1} />
        <directionalLight position={[-3, 4, -3]} intensity={0.4} />

        <Grid
          args={[10, 10]}
          cellSize={0.04}
          cellThickness={0.5}
          cellColor="#c0c0c8"
          sectionSize={0.2}
          sectionThickness={1}
          sectionColor="#a0a0b0"
          fadeDistance={8}
          infiniteGrid
        />

        {state.design.tubes.map(t => <TubeMesh key={t.id} tube={t} />)}
        {state.design.connectors.map(c => {
          const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
          const key = pk(c.position)
          const connected = state.design.tubes.filter(t => {
            const end = tubeFarConnector(t)
            return pk(t.position) === key || pk(end) === key
          })
          return <ConnectorMesh key={c.id} connector={c} connectedTubes={connected} />
        })}
        {state.design.panels.map(p => <PanelMesh key={p.id} panel={p} />)}
        {state.design.slides.map(s => <SlideMesh key={s.id} slide={s} />)}
        {(state.design.corners ?? []).map(k => <CornerMesh key={k.id} corner={k} />)}
        {(state.design.bridges ?? []).map(b => <BridgeMesh key={b.id} bridge={b} />)}

        <DeleteButton />
        <Controls controlsRef={controlsRef} />

        <GizmoHelper alignment="bottom-left" margin={[60, 60]}>
          <GizmoViewport axisColors={['#ef4444', '#22c55e', '#3b82f6']} labelColor="white" />
        </GizmoHelper>
      </Canvas>

      <div className="absolute bottom-4 right-4 flex flex-col gap-1">
        <button
          onClick={() => handleZoom(true)}
          className="w-9 h-9 bg-gray-800/80 hover:bg-gray-700 text-white rounded-lg text-lg flex items-center justify-center backdrop-blur cursor-pointer transition-colors"
        >
          +
        </button>
        <button
          onClick={() => handleZoom(false)}
          className="w-9 h-9 bg-gray-800/80 hover:bg-gray-700 text-white rounded-lg text-lg flex items-center justify-center backdrop-blur cursor-pointer transition-colors"
        >
          −
        </button>
      </div>

      {state.selectedId && (
        <div className="absolute bottom-4 right-16">
          <button
            onClick={handleSetPivot}
            className="h-9 px-3 bg-gray-800/80 hover:bg-gray-700 text-white rounded-lg text-xs flex items-center justify-center backdrop-blur cursor-pointer transition-colors"
          >
            Set as Pivot
          </button>
        </div>
      )}
    </div>
  )
}
