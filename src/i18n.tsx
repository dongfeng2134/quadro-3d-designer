import { createContext, useCallback, useContext, useState, type ReactNode } from 'react'

export type Lang = 'en' | 'zh'

const STORAGE_KEY = 'quadro-lang'

type Dict = Record<string, string>

const en: Dict = {
  'app.title': 'QUADRO Designer',
  'app.subtitle': 'Designer',
  'link.github': 'View source on GitHub',

  // toolbar sections
  'section.color': 'Color',
  'section.tubeLength': 'Tube Length',
  'section.connector': 'Connector',
  'section.editTube': 'Edit Tube',
  'section.editCorner': 'Edit Corner',
  'section.editSlide': 'Edit Slide',
  'section.editBridge': 'Edit Bridge',
  'section.editPanel': 'Edit Panel',
  'section.file': 'File',
  'section.autosave': 'Auto-save to Disk',
  'section.selected': '{n} selected',

  // buttons / labels
  'btn.add45': 'Add 45° Corner',
  'btn.pickDirection': 'Pick a direction…',
  'label.curved': 'Curved (Half-circle)',
  'btn.deleteItems': 'Delete {n} items',
  'btn.boxSelect': 'Box select',
  'btn.stopBoxSelect': 'Exit selection',
  'btn.undo': 'Undo',
  'btn.redo': 'Redo',
  'label.moveSelection': 'Drag the colored arrows in the scene to move the selected assemblies together.',
  'label.cameraControls': 'Left-drag: box select · Right-drag: rotate · Middle-drag: pan · Wheel: zoom · Alt: free move',
  'btn.rotateLeft': '↺ Left 90°',
  'btn.rotateRight': '↻ Right 90°',
  'btn.addPanel': 'Add Panel',
  'btn.select2ndTube': 'Select 2nd Tube',
  'btn.addSlide': 'Add Slide',
  'btn.selectVerticalTube': 'Select Vertical Tube',
  'btn.addBridge': 'Add Bridge',
  'btn.selectParallelTube': 'Select Parallel Tube',
  'btn.deleteTube': 'Delete Tube',
  'btn.flipDirection': 'Flip Direction',
  'btn.deleteCorner': 'Delete Corner',
  'btn.flipSide': 'Flip Side',
  'btn.deletePanel': 'Delete Panel',
  'btn.deleteSlide': 'Delete Slide',
  'btn.deleteBridge': 'Delete Bridge',
  'btn.import': 'Import',
  'btn.exportQdf': 'Export QDF',
  'btn.exportJson': 'Export JSON',
  'btn.clearAll': 'Clear All',
  'label.stripes': 'Stripes: {dir}',
  'stripes.vertical': 'Vertical',
  'stripes.horizontal': 'Horizontal',

  // panel materials
  'mat.solid': 'Solid',
  'mat.glass': 'Glass',
  'mat.net': 'Net',
  'mat.climb': 'Climb',
  'mat.mirror': 'Mirror',
  'mat.rainbow': 'Rainbow',
  'mat.trampoline': 'Tramp',

  // file sync
  'fs.newFile': 'New file…',
  'fs.openFile': 'Open file…',
  'fs.unavailable': 'Unavailable here. Open via localhost in Chrome/Edge (not a LAN IP over http). Use Export JSON to save manually.',
  'fs.saving': 'saving…',
  'fs.saved': 'saved ✓',
  'fs.error': 'error',

  // parts list
  'parts.title': 'Parts List',
  'parts.tubes': 'Tubes',
  'parts.connectors': 'Connectors',
  'parts.panels': 'Panels',
  'parts.corner45': '45° Corner',
  'parts.total': 'Total Parts',

  // colors
  'color.red': 'red',
  'color.green': 'green',
  'color.blue': 'blue',
  'color.yellow': 'yellow',

  // connector shapes
  'conn.1end': '1-Way End Cap',
  'conn.2straight': '2-Way Straight',
  'conn.2L': '2-Way L-Bend',
  'conn.3T': '3-Way T-Joint',
  'conn.3corner': '3-Way Corner',
  'conn.4cross': '4-Way Cross',
  'conn.4Tcross': '4-Way T-Cross',
  'conn.4corner': '4-Way Corner',
  'conn.5way': '5-Way Joint',
  'conn.6way': '6-Way Joint',

  // toasts / dialogs
  'toast.imported': 'Imported {name}',
  'toast.importFailed': 'Import failed: {err}',
  'toast.readError': 'could not read file',
  'toast.badFormat': 'unrecognized file format',
  'toast.qdfDropped': 'QDF is standard-only — dropped {items}. Use Export JSON to keep everything.',
  'toast.autoSaving': 'Auto-saving to "{name}"',
  'toast.openedAutoSaving': 'Opened & auto-saving to "{name}"',
  'toast.panelBoundary': 'Some tubes kept — they are panel boundaries. Delete the panel first.',
  'toast.attachTubeFirst': 'Attach the diagonal tube to the corner first, then flip.',
  'toast.previewReadOnly': 'Live preview is read-only. Edit the file with the CLI.',
  'drop.tubes': '{n} curved tube(s)',
  'drop.panels': '{n} panel(s)',
  'drop.slides': '{n} slide(s)',
  'confirm.clearAll': 'Clear all? This cannot be undone.',

  // local file preview
  'preview.readOnly': 'Live file preview · read only',
  'preview.connecting': 'Connecting to the local file…',
  'preview.reconnecting': 'Connection lost; retrying…',
  'preview.fileError': 'File error: {err}. Showing the last valid design.',
}

const zh: Dict = {
  'app.title': 'QUADRO 攀爬架设计器',
  'app.subtitle': '攀爬架设计器',
  'link.github': '在 GitHub 查看源码',

  'section.color': '颜色',
  'section.tubeLength': '管子长度',
  'section.connector': '连接件',
  'section.editTube': '编辑管子',
  'section.editCorner': '编辑拐角',
  'section.editSlide': '编辑滑梯',
  'section.editBridge': '编辑吊桥',
  'section.editPanel': '编辑面板',
  'section.file': '文件',
  'section.autosave': '自动保存到磁盘',
  'section.selected': '已选 {n} 个',

  'btn.add45': '添加 45° 拐角',
  'btn.pickDirection': '选择方向…',
  'label.curved': '弯管（半圆）',
  'btn.deleteItems': '删除 {n} 个',
  'btn.boxSelect': '框选模式',
  'btn.stopBoxSelect': '退出框选',
  'btn.undo': '撤销',
  'btn.redo': '重做',
  'label.moveSelection': '拖动场景中的彩色箭头，把选中的组件整体移动。',
  'label.cameraControls': '左键拖动框选 · 右键旋转 · 中键平移 · 滚轮缩放 · Alt 自由移动',
  'btn.rotateLeft': '↺ 左转 90°',
  'btn.rotateRight': '↻ 右转 90°',
  'btn.addPanel': '添加面板',
  'btn.select2ndTube': '选择第二根管子',
  'btn.addSlide': '添加滑梯',
  'btn.selectVerticalTube': '选择竖直管子',
  'btn.addBridge': '添加吊桥',
  'btn.selectParallelTube': '选择平行管子',
  'btn.deleteTube': '删除管子',
  'btn.flipDirection': '翻转方向',
  'btn.deleteCorner': '删除拐角',
  'btn.flipSide': '翻转朝向',
  'btn.deletePanel': '删除面板',
  'btn.deleteSlide': '删除滑梯',
  'btn.deleteBridge': '删除吊桥',
  'btn.import': '导入',
  'btn.exportQdf': '导出 QDF',
  'btn.exportJson': '导出 JSON',
  'btn.clearAll': '清空全部',
  'label.stripes': '条纹方向：{dir}',
  'stripes.vertical': '竖直',
  'stripes.horizontal': '水平',

  'mat.solid': '实心',
  'mat.glass': '玻璃',
  'mat.net': '网',
  'mat.climb': '攀爬',
  'mat.mirror': '镜面',
  'mat.rainbow': '彩虹',
  'mat.trampoline': '蹦床',

  'fs.newFile': '新建文件…',
  'fs.openFile': '打开文件…',
  'fs.unavailable': '此环境不可用。请在 Chrome/Edge 中通过 localhost 打开（不要用局域网 IP 的 http）。可用「导出 JSON」手动保存。',
  'fs.saving': '保存中…',
  'fs.saved': '已保存 ✓',
  'fs.error': '错误',

  'parts.title': '零件清单',
  'parts.tubes': '管子',
  'parts.connectors': '连接件',
  'parts.panels': '面板',
  'parts.corner45': '45° 拐角',
  'parts.total': '零件总数',

  'color.red': '红',
  'color.green': '绿',
  'color.blue': '蓝',
  'color.yellow': '黄',

  'conn.1end': '1 通端帽',
  'conn.2straight': '2 通直通',
  'conn.2L': '2 通弯头',
  'conn.3T': '3 通 T 型',
  'conn.3corner': '3 通角',
  'conn.4cross': '4 通十字',
  'conn.4Tcross': '4 通 T 型',
  'conn.4corner': '4 通角',
  'conn.5way': '5 通',
  'conn.6way': '6 通',

  'toast.imported': '已导入 {name}',
  'toast.importFailed': '导入失败：{err}',
  'toast.readError': '无法读取文件',
  'toast.badFormat': '无法识别的文件格式',
  'toast.qdfDropped': 'QDF 仅支持标准件——已丢弃 {items}。用「导出 JSON」保留全部内容。',
  'toast.autoSaving': '正在自动保存到 “{name}”',
  'toast.openedAutoSaving': '已打开并自动保存到 “{name}”',
  'toast.panelBoundary': '部分管子已保留——它们是面板的边界。请先删除面板。',
  'toast.attachTubeFirst': '请先把斜管接到拐角上，再翻转。',
  'toast.previewReadOnly': '实时预览为只读模式，请使用 CLI 修改文件。',
  'drop.tubes': '{n} 根弯管',
  'drop.panels': '{n} 个面板',
  'drop.slides': '{n} 个滑梯',
  'confirm.clearAll': '确定清空全部？此操作无法撤销。',

  // local file preview
  'preview.readOnly': '本地文件预览 · 只读',
  'preview.connecting': '正在连接本地文件…',
  'preview.reconnecting': '连接中断，正在重试…',
  'preview.fileError': '文件错误：{err}。当前继续显示上次有效版本。',
}

const dicts: Record<Lang, Dict> = { en, zh }

function detectLang(): Lang {
  try {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (saved === 'en' || saved === 'zh') return saved
  } catch { /* ignore */ }
  const nav = (typeof navigator !== 'undefined' && navigator.language) || 'en'
  return nav.toLowerCase().startsWith('zh') ? 'zh' : 'en'
}

type TFn = (key: string, vars?: Record<string, string | number>) => string

interface I18nCtx {
  lang: Lang
  setLang: (l: Lang) => void
  t: TFn
}

const Ctx = createContext<I18nCtx>({ lang: 'en', setLang: () => {}, t: (k) => k })

export function LanguageProvider({ children }: { children: ReactNode }) {
  const [lang, setLangState] = useState<Lang>(detectLang)

  const setLang = useCallback((l: Lang) => {
    setLangState(l)
    try { localStorage.setItem(STORAGE_KEY, l) } catch { /* ignore */ }
  }, [])

  const t = useCallback<TFn>((key, vars) => {
    // Fall back en → key so a translated sentence passed in (not a key) is
    // returned unchanged — lets toasts hold either a key or a ready string.
    let s = dicts[lang][key] ?? dicts.en[key] ?? key
    if (vars) for (const [k, v] of Object.entries(vars)) s = s.replaceAll(`{${k}}`, String(v))
    return s
  }, [lang])

  return <Ctx.Provider value={{ lang, setLang, t }}>{children}</Ctx.Provider>
}

// eslint-disable-next-line react-refresh/only-export-components
export function useI18n() {
  return useContext(Ctx)
}
