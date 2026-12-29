import { useRef } from 'react'
import type { TubeColor, TubeLength, PanelMaterial } from '../utils/types'
import { TUBE_LENGTHS, COLOR_HEX, tubeFarConnector } from '../utils/types'
import { parseQDF, designToQDFResult } from '../utils/qdfParser'
import { useDesign } from '../store/designStore'
import { useI18n } from '../i18n'
import FileSync from './FileSync'

const COLORS: TubeColor[] = ['red', 'green', 'blue', 'yellow']
const MATERIALS: { key: PanelMaterial; labelKey: string }[] = [
  { key: 'solid', labelKey: 'mat.solid' },
  { key: 'glass', labelKey: 'mat.glass' },
  { key: 'net', labelKey: 'mat.net' },
  { key: 'climb', labelKey: 'mat.climb' },
  { key: 'mirror', labelKey: 'mat.mirror' },
  { key: 'rainbow', labelKey: 'mat.rainbow' },
  { key: 'trampoline', labelKey: 'mat.trampoline' },
]

export default function Toolbar() {
  const { state, dispatch, preview } = useDesign()
  const { t, lang, setLang } = useI18n()
  const fileRef = useRef<HTMLInputElement>(null)

  const handleImport = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (!file) return
    file.text().then(text => {
      const trimmed = text.trim()
      // Detect by content (robust on Android, where the file name / extension is
      // not always preserved and .qdf files may arrive without an extension).
      const looksJson = trimmed.startsWith('{') || trimmed.startsWith('[') || file.name.toLowerCase().endsWith('.json')
      const design = looksJson ? JSON.parse(trimmed) : parseQDF(text)
      if (!design || typeof design !== 'object') throw new Error(t('toast.badFormat'))
      dispatch({ type: 'SET_DESIGN', design })
      dispatch({ type: 'SET_TOAST', message: t('toast.imported', { name: file.name }) })
    }).catch((err: unknown) => {
      dispatch({ type: 'SET_TOAST', message: t('toast.importFailed', { err: err instanceof Error ? err.message : t('toast.readError') }) })
    })
    e.target.value = ''
  }

  const handleExport = () => {
    const { text, skipped } = designToQDFResult(state.design)
    const blob = new Blob([text], { type: 'text/plain' })
    const a = document.createElement('a')
    a.href = URL.createObjectURL(blob)
    a.download = 'design.qdf'
    a.click()
    const dropped: string[] = []
    if (skipped > 0) dropped.push(t('drop.tubes', { n: skipped }))
    if (state.design.panels.length > 0) dropped.push(t('drop.panels', { n: state.design.panels.length }))
    if (state.design.slides.length > 0) dropped.push(t('drop.slides', { n: state.design.slides.length }))
    if (dropped.length > 0) {
      dispatch({ type: 'SET_TOAST', message: t('toast.qdfDropped', { items: dropped.join(', ') }) })
    }
  }

  const handleExportJSON = () => {
    const blob = new Blob([JSON.stringify(state.design, null, 2)], { type: 'application/json' })
    const a = document.createElement('a')
    a.href = URL.createObjectURL(blob)
    a.download = 'design.json'
    a.click()
  }

  const handleDelete = () => dispatch({ type: 'DELETE_SELECTED' })

  const handleClear = () => {
    if (window.confirm(t('confirm.clearAll'))) {
      dispatch({ type: 'CLEAR' })
    }
  }

  // a 45° corner can only be added at an endpoint: a connector with exactly one
  // tube and no corner already attached
  const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
  const selConn = state.selectedId ? state.design.connectors.find(c => c.id === state.selectedId) : null
  const isEndpoint = (() => {
    if (!selConn) return false
    const here = pk(selConn.position)
    const tubeCount = state.design.tubes.filter(t => pk(t.position) === here || pk(tubeFarConnector(t)) === here).length
    const bent = state.design.corners.some(cn => pk(cn.jointPos) === here)
    return tubeCount === 1 && !bent
  })()

  return (
    <div className="order-2 md:order-1 w-full md:w-56 max-h-[45vh] md:max-h-none bg-gray-900 text-white p-4 flex flex-col gap-4 overflow-y-auto border-t md:border-t-0 md:border-r border-gray-800 flex-shrink-0">
      <div className="flex items-start justify-between gap-2">
        <h1 className="text-base font-bold tracking-tight leading-tight">
          QUADRO<br />
          <span className="text-gray-300 font-semibold">{t('app.subtitle')}</span>
        </h1>
        <div className="flex items-center gap-1 flex-shrink-0">
          <a
            href="https://github.com/vokako/quadro-3d-designer"
            target="_blank"
            rel="noopener noreferrer"
            title={t('link.github')}
            aria-label={t('link.github')}
            className="text-gray-300 hover:text-white bg-gray-800 hover:bg-gray-700 p-1.5 rounded transition-colors cursor-pointer inline-flex"
          >
            <svg viewBox="0 0 16 16" width="16" height="16" fill="currentColor" aria-hidden="true">
              <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8z" />
            </svg>
          </a>
          <button
            onClick={() => setLang(lang === 'zh' ? 'en' : 'zh')}
            className="text-xs bg-gray-800 hover:bg-gray-700 text-gray-300 px-2 py-1 rounded transition-colors cursor-pointer"
            title="Switch language / 切换语言"
          >
            {lang === 'zh' ? 'EN' : '中文'}
          </button>
        </div>
      </div>

      <p className="text-[10px] leading-relaxed text-gray-500">
        {t('label.cameraControls')}
      </p>

      <div className="grid grid-cols-2 gap-1">
        <button
          onClick={() => dispatch({ type: 'UNDO' })}
          disabled={state.past.length === 0}
          className="text-xs bg-gray-800 hover:bg-gray-700 disabled:opacity-35 disabled:cursor-not-allowed text-gray-300 py-1.5 rounded transition-colors cursor-pointer"
        >
          ↶ {t('btn.undo')}
        </button>
        <button
          onClick={() => dispatch({ type: 'REDO' })}
          disabled={state.future.length === 0}
          className="text-xs bg-gray-800 hover:bg-gray-700 disabled:opacity-35 disabled:cursor-not-allowed text-gray-300 py-1.5 rounded transition-colors cursor-pointer"
        >
          ↷ {t('btn.redo')}
        </button>
      </div>

      <Section title={t('section.color')}>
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

      <Section title={t('section.tubeLength')}>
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

      {state.selectedId && state.design.connectors.some(c => c.id === state.selectedId) && (
        <Section title={t('section.connector')}>
          {isEndpoint && (
            <button
              onClick={() => dispatch({ type: 'TOGGLE_DIAGONAL' })}
              className={`w-full text-xs py-2 rounded transition-colors cursor-pointer ${
                state.diagonal ? 'bg-blue-600 text-white' : 'bg-gray-800 text-gray-300 hover:bg-gray-700'
              }`}
            >
              {state.diagonal ? t('btn.pickDirection') : t('btn.add45')}
            </button>
          )}
          <label className="flex items-center gap-2 text-xs text-gray-300 cursor-pointer mt-2">
            <input
              type="checkbox"
              checked={state.curved}
              onChange={() => dispatch({ type: 'TOGGLE_CURVED' })}
              className="accent-blue-500"
            />
            {t('label.curved')}
          </label>
        </Section>
      )}

      {state.selectedIds.length > 1 && (
        <Section title={t('section.selected', { n: state.selectedIds.length })}>
          {!preview && (
            <p className="text-[11px] leading-snug text-gray-400 mb-2">
              {t('label.moveSelection')}
            </p>
          )}
          <button
            onClick={handleDelete}
            className="w-full bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {t('btn.deleteItems', { n: state.selectedIds.length })}
          </button>
        </Section>
      )}

      {state.selectedId && state.design.tubes.some(t => t.id === state.selectedId) && (
        <Section title={t('section.editTube')}>
          <div className="flex gap-2 mb-2">
            {COLORS.map(c => (
              <button
                key={c}
                onClick={() => dispatch({ type: 'EDIT_TUBE_COLOR', tubeId: state.selectedId!, color: c })}
                className="w-7 h-7 rounded-md border-2 transition-all cursor-pointer"
                style={{
                  backgroundColor: COLOR_HEX[c],
                  borderColor: state.design.tubes.find(t => t.id === state.selectedId)?.color === c ? '#fff' : 'transparent',
                }}
              />
            ))}
          </div>
          {state.design.tubes.find(t => t.id === state.selectedId)?.curved && (
            <div className="flex gap-1 mb-2">
              <button
                onClick={() => dispatch({ type: 'ROTATE_CURVE', tubeId: state.selectedId!, direction: -1 })}
                className="flex-1 bg-gray-700 hover:bg-gray-600 text-white text-sm py-1.5 rounded transition-colors cursor-pointer"
              >
                {t('btn.rotateLeft')}
              </button>
              <button
                onClick={() => dispatch({ type: 'ROTATE_CURVE', tubeId: state.selectedId!, direction: 1 })}
                className="flex-1 bg-gray-700 hover:bg-gray-600 text-white text-sm py-1.5 rounded transition-colors cursor-pointer"
              >
                {t('btn.rotateRight')}
              </button>
            </div>
          )}
          <button
            onClick={() => dispatch({ type: 'ADD_PANEL', tubeId: state.selectedId! })}
            className="w-full bg-amber-800 hover:bg-amber-700 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
          >
            {state.panelFirstTube ? t('btn.select2ndTube') : t('btn.addPanel')}
          </button>
          <button
            onClick={() => dispatch({ type: 'ADD_SLIDE', tubeId: state.selectedId! })}
            className="w-full bg-teal-800 hover:bg-teal-700 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
          >
            {state.slideFirstTube ? t('btn.selectVerticalTube') : t('btn.addSlide')}
          </button>
          <button
            onClick={() => dispatch({ type: 'ADD_BRIDGE', tubeId: state.selectedId! })}
            className="w-full bg-amber-900 hover:bg-amber-800 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
          >
            {state.bridgeFirstTube ? t('btn.selectParallelTube') : t('btn.addBridge')}
          </button>
          <button
            onClick={handleDelete}
            className="w-full bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {t('btn.deleteTube')}
          </button>
        </Section>
      )}

      {state.selectedId && state.design.corners.some(k => k.id === state.selectedId) && (
        <Section title={t('section.editCorner')}>
          <button
            onClick={() => dispatch({ type: 'FLIP_CORNER', cornerId: state.selectedId! })}
            className="w-full bg-gray-700 hover:bg-gray-600 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
          >
            {t('btn.flipDirection')}
          </button>
          <button
            onClick={handleDelete}
            className="w-full bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {t('btn.deleteCorner')}
          </button>
        </Section>
      )}

      {state.selectedId && state.design.slides.some(s => s.id === state.selectedId) && (
        <Section title={t('section.editSlide')}>
          <div className="flex gap-2 mb-2">
            {COLORS.map(c => (
              <button
                key={c}
                onClick={() => dispatch({ type: 'EDIT_SLIDE_COLOR', slideId: state.selectedId!, color: COLOR_HEX[c] })}
                className="w-7 h-7 rounded-md border-2 transition-all cursor-pointer"
                style={{
                  backgroundColor: COLOR_HEX[c],
                  borderColor: state.design.slides.find(s => s.id === state.selectedId)?.color === COLOR_HEX[c] ? '#fff' : 'transparent',
                }}
              />
            ))}
          </div>
          <button
            onClick={() => dispatch({ type: 'FLIP_SLIDE', slideId: state.selectedId! })}
            className="w-full bg-gray-700 hover:bg-gray-600 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
          >
            {t('btn.flipDirection')}
          </button>
          <button
            onClick={handleDelete}
            className="w-full bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {t('btn.deleteSlide')}
          </button>
        </Section>
      )}

      {state.selectedId && state.design.bridges.some(b => b.id === state.selectedId) && (
        <Section title={t('section.editBridge')}>
          <div className="flex gap-2 mb-2">
            {COLORS.map(c => (
              <button
                key={c}
                onClick={() => dispatch({ type: 'EDIT_BRIDGE_COLOR', bridgeId: state.selectedId!, color: COLOR_HEX[c] })}
                className="w-7 h-7 rounded-md border-2 transition-all cursor-pointer"
                style={{
                  backgroundColor: COLOR_HEX[c],
                  borderColor: state.design.bridges.find(b => b.id === state.selectedId)?.color === COLOR_HEX[c] ? '#fff' : 'transparent',
                }}
              />
            ))}
          </div>
          <button
            onClick={handleDelete}
            className="w-full bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {t('btn.deleteBridge')}
          </button>
        </Section>
      )}

      {state.selectedId && state.design.panels.some(p => p.id === state.selectedId) && (
        <Section title={t('section.editPanel')}>
          <div className="flex gap-2 mb-2">
            {COLORS.map(c => (
              <button
                key={c}
                onClick={() => dispatch({ type: 'EDIT_PANEL_COLOR', panelId: state.selectedId!, color: COLOR_HEX[c] })}
                className="w-7 h-7 rounded-md border-2 transition-all cursor-pointer"
                style={{
                  backgroundColor: COLOR_HEX[c],
                  borderColor: state.design.panels.find(p => p.id === state.selectedId)?.color === COLOR_HEX[c] ? '#fff' : 'transparent',
                }}
              />
            ))}
          </div>
          <div className="grid grid-cols-3 gap-1 mb-2">
            {MATERIALS.map(m => {
              const cur = state.design.panels.find(p => p.id === state.selectedId)?.material || 'solid'
              return (
                <button
                  key={m.key}
                  onClick={() => dispatch({ type: 'SET_PANEL_MATERIAL', panelId: state.selectedId!, material: m.key })}
                  className={`text-xs py-1.5 rounded transition-colors cursor-pointer ${
                    cur === m.key ? 'bg-blue-600 text-white' : 'bg-gray-800 text-gray-300 hover:bg-gray-700'
                  }`}
                >
                  {t(m.labelKey)}
                </button>
              )
            })}
          </div>
          {state.design.panels.find(p => p.id === state.selectedId)?.material === 'rainbow' && (
            <button
              onClick={() => dispatch({ type: 'TOGGLE_RAINBOW_DIR', panelId: state.selectedId! })}
              className="w-full bg-gray-700 hover:bg-gray-600 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
            >
              {t('label.stripes', { dir: state.design.panels.find(p => p.id === state.selectedId)?.rainbowVertical ? t('stripes.vertical') : t('stripes.horizontal') })}
            </button>
          )}
          <button
            onClick={() => dispatch({ type: 'FLIP_PANEL', panelId: state.selectedId! })}
            className="w-full bg-gray-700 hover:bg-gray-600 text-white text-sm py-2 rounded transition-colors cursor-pointer mb-1"
          >
            {t('btn.flipSide')}
          </button>
          <button
            onClick={handleDelete}
            className="w-full bg-red-700 hover:bg-red-600 text-white text-sm py-2 rounded transition-colors cursor-pointer"
          >
            {t('btn.deletePanel')}
          </button>
        </Section>
      )}

      <div className="mt-auto flex flex-col gap-2">
        {!preview && <FileSync />}
        <Section title={t('section.file')}>
          <div className="flex flex-col gap-1">
            <input
              ref={fileRef}
              type="file"
              accept=".qdf,.json,application/json,text/plain,*/*"
              onChange={handleImport}
              style={{ position: 'absolute', width: 1, height: 1, opacity: 0, overflow: 'hidden', pointerEvents: 'none' }}
              tabIndex={-1}
              aria-hidden="true"
            />
            <Btn onClick={() => { if (fileRef.current) { fileRef.current.value = ''; fileRef.current.click() } }}>{t('btn.import')}</Btn>
            <Btn onClick={handleExport}>{t('btn.exportQdf')}</Btn>
            <Btn onClick={handleExportJSON}>{t('btn.exportJson')}</Btn>
            <button
              onClick={handleClear}
              className="text-xs bg-red-900 hover:bg-red-700 text-red-300 py-1.5 px-3 rounded transition-colors cursor-pointer text-left"
            >
              {t('btn.clearAll')}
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
