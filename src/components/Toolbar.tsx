import { useRef } from 'react'
import type { TubeColor, TubeLength } from '../utils/types'
import { TUBE_LENGTHS, COLOR_HEX } from '../utils/types'
import { parseQDF, designToQDF } from '../utils/qdfParser'
import { useDesign } from '../store/designStore'

const COLORS: TubeColor[] = ['red', 'green', 'blue', 'yellow']

export default function Toolbar() {
  const { state, dispatch } = useDesign()
  const fileRef = useRef<HTMLInputElement>(null)

  const handleImport = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (!file) return
    file.text().then(text => {
      dispatch({ type: 'SET_DESIGN', design: parseQDF(text) })
    })
    e.target.value = ''
  }

  const handleExport = () => {
    const blob = new Blob([designToQDF(state.design)], { type: 'text/plain' })
    const a = document.createElement('a')
    a.href = URL.createObjectURL(blob)
    a.download = 'design.qdf'
    a.click()
  }

  const handleSave = () => {
    localStorage.setItem('quadro-design', JSON.stringify(state.design))
  }

  const handleLoad = () => {
    const data = localStorage.getItem('quadro-design')
    if (data) dispatch({ type: 'SET_DESIGN', design: JSON.parse(data) })
  }

  const handleDelete = () => dispatch({ type: 'DELETE_SELECTED' })

  return (
    <div className="w-56 bg-gray-900 text-white p-4 flex flex-col gap-4 overflow-y-auto border-r border-gray-800">
      <h1 className="text-lg font-bold tracking-tight">QUADRO Designer</h1>

      <Section title="Color">
        <div className="flex gap-2">
          {COLORS.map(c => (
            <button
              key={c}
              onClick={() => dispatch({ type: 'SET_COLOR', color: c })}
              className="w-8 h-8 rounded-md border-2 transition-all cursor-pointer"
              style={{
                backgroundColor: COLOR_HEX[c],
                borderColor: state.selectedColor === c ? '#fff' : 'transparent',
                transform: state.selectedColor === c ? 'scale(1.15)' : 'scale(1)',
              }}
            />
          ))}
        </div>
      </Section>

      <Section title="Tube Length">
        <div className="grid grid-cols-3 gap-1">
          {TUBE_LENGTHS.map(l => (
            <button
              key={l}
              onClick={() => dispatch({ type: 'SET_LENGTH', length: l as TubeLength })}
              className={`text-xs py-1.5 rounded transition-colors cursor-pointer ${
                state.selectedLength === l
                  ? 'bg-blue-600 text-white'
                  : 'bg-gray-800 text-gray-300 hover:bg-gray-700'
              }`}
            >
              {l}cm
            </button>
          ))}
        </div>
      </Section>

      <Section title="Room">
        <div className="flex items-center gap-2 mb-2">
          <button
            onClick={() => dispatch({ type: 'TOGGLE_ROOM' })}
            className={`text-xs px-3 py-1 rounded cursor-pointer ${state.showRoom ? 'bg-blue-600' : 'bg-gray-800'}`}
          >
            {state.showRoom ? 'Hide' : 'Show'}
          </button>
        </div>
        {state.showRoom && (
          <div className="flex flex-col gap-1">
            {(['W', 'H', 'D'] as const).map((label, i) => (
              <div key={label} className="flex items-center gap-2 text-xs">
                <span className="w-4 text-gray-400">{label}</span>
                <input
                  type="number"
                  value={state.roomSize[i]}
                  onChange={e => {
                    const s = [...state.roomSize] as [number, number, number]
                    s[i] = Number(e.target.value) || 0
                    dispatch({ type: 'SET_ROOM', size: s })
                  }}
                  className="flex-1 bg-gray-800 rounded px-2 py-1 text-white w-full"
                />
                <span className="text-gray-500">cm</span>
              </div>
            ))}
          </div>
        )}
      </Section>

      {state.selectedId && (
        <button
          onClick={handleDelete}
          className="bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
        >
          Delete Selected
        </button>
      )}

      <div className="mt-auto flex flex-col gap-2">
        <Section title="File">
          <div className="flex flex-col gap-1">
            <input ref={fileRef} type="file" accept=".qdf" onChange={handleImport} className="hidden" />
            <Btn onClick={() => fileRef.current?.click()}>Import QDF</Btn>
            <Btn onClick={handleExport}>Export QDF</Btn>
            <Btn onClick={handleSave}>Save</Btn>
            <Btn onClick={handleLoad}>Load</Btn>
          </div>
        </Section>
      </div>
    </div>
  )
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div>
      <div className="text-[10px] uppercase tracking-wider text-gray-500 mb-1.5">{title}</div>
      {children}
    </div>
  )
}

function Btn({ onClick, children }: { onClick: () => void; children: React.ReactNode }) {
  return (
    <button
      onClick={onClick}
      className="text-xs bg-gray-800 hover:bg-gray-700 text-gray-300 py-1.5 px-3 rounded transition-colors cursor-pointer text-left"
    >
      {children}
    </button>
  )
}
