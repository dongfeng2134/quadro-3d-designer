import type { TubeColor } from '../utils/types'
import { TUBE_LENGTHS, COLOR_HEX } from '../utils/types'
import { useDesign } from '../store/designStore'

export default function PartsList() {
  const { state } = useDesign()
  const { tubes, connectors } = state.design

  const tubeCounts: Record<string, number> = {}
  const colorCounts: Record<TubeColor, number> = { red: 0, green: 0, blue: 0, yellow: 0 }

  for (const t of tubes) {
    const key = `${t.length}cm`
    tubeCounts[key] = (tubeCounts[key] || 0) + 1
    colorCounts[t.color] = (colorCounts[t.color] || 0) + 1
  }

  const total = tubes.length + connectors.length
  if (total === 0) return null

  return (
    <div className="w-52 bg-gray-900 text-white p-4 overflow-y-auto border-l border-gray-800">
      <div className="text-[10px] uppercase tracking-wider text-gray-500 mb-3">Parts List</div>

      <div className="mb-4">
        <div className="text-xs text-gray-400 mb-1">Tubes ({tubes.length})</div>
        {TUBE_LENGTHS.map(l => {
          const key = `${l}cm`
          const count = tubeCounts[key]
          if (!count) return null
          return (
            <div key={l} className="flex justify-between text-xs py-0.5">
              <span className="text-gray-300">{key}</span>
              <span className="text-gray-500">×{count}</span>
            </div>
          )
        })}
      </div>

      <div className="mb-4">
        <div className="text-xs text-gray-400 mb-1">By Color</div>
        {(Object.entries(colorCounts) as [TubeColor, number][]).map(([color, count]) => {
          if (!count) return null
          return (
            <div key={color} className="flex items-center gap-2 text-xs py-0.5">
              <span className="w-2.5 h-2.5 rounded-full inline-block" style={{ backgroundColor: COLOR_HEX[color] }} />
              <span className="text-gray-300 capitalize">{color}</span>
              <span className="ml-auto text-gray-500">×{count}</span>
            </div>
          )
        })}
      </div>

      <div>
        <div className="text-xs text-gray-400 mb-1">Connectors</div>
        <div className="flex justify-between text-xs py-0.5">
          <span className="text-gray-300">Standard</span>
          <span className="text-gray-500">×{connectors.length}</span>
        </div>
      </div>

      <div className="mt-4 pt-3 border-t border-gray-800">
        <div className="flex justify-between text-xs font-medium">
          <span>Total Parts</span>
          <span>{total}</span>
        </div>
      </div>
    </div>
  )
}
