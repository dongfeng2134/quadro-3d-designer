import { useRef } from 'react'
import type { TubeColor, TubeLength, SelectedColor } from '../utils/types'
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

  const handleClear = () => {
    if (window.confirm('Clear all? This cannot be undone.')) {
      dispatch({ type: 'CLEAR' })
    }
  }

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
          <button
            onClick={() => dispatch({ type: 'SET_COLOR', color: 'random' })}
            className="w-8 h-8 rounded-md border-2 transition-all cursor-pointer text-[10px] font-bold"
            style={{
              background: 'conic-gradient(#e53e3e, #ecc94b, #38a169, #3182ce, #e53e3e)',
              borderColor: state.selectedColor === 'random' ? '#fff' : 'transparent',
              transform: state.selectedColor === 'random' ? 'scale(1.15)' : 'scale(1)',
            }}
          />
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

      {state.selectedId && state.design.tubes.some(t => t.id === state.selectedId) && (
        <div className="flex flex-col gap-1">
          <button
            onClick={() => dispatch({ type: 'ADD_PANEL', tubeId: state.selectedId! })}
            className="bg-amber-800 hover:bg-amber-700 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {state.panelFirstTube ? 'Select 2nd Tube' : 'Add Panel'}
          </button>
          <button
            onClick={handleDelete}
            className="bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
          Delete Selected
          </button>
        </div>
      )}

      {state.selectedId && state.design.panels.some(p => p.id === state.selectedId) && (
        <button
          onClick={handleDelete}
          className="bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
        >
          Delete Panel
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
            <button
              onClick={handleClear}
              className="text-xs bg-red-900 hover:bg-red-700 text-red-300 py-1.5 px-3 rounded transition-colors cursor-pointer text-left"
            >
              Clear All
            </button>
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
