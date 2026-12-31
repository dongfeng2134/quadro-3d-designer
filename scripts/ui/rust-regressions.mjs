import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from '@playwright/test'
import { cameraFor, project } from './test-math.mjs'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const browser = await chromium.launch({ headless: true })

async function openPage({ savedState = null, language = 'en' } = {}) {
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    acceptDownloads: true,
  })
  const page = await context.newPage()
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.addInitScript(({ savedState, language }) => {
    if (sessionStorage.getItem('__quadro_regression_seeded')) return
    sessionStorage.setItem('__quadro_regression_seeded', '1')
    localStorage.setItem('quadro-lang', language)
    if (savedState) localStorage.setItem('quadro-autosave', JSON.stringify(savedState))
    else localStorage.removeItem('quadro-autosave')
  }, { savedState, language })
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__?.controls?.viewport, {
    timeout: 30000,
  })
  await page.waitForTimeout(250)
  return { context, page, errors }
}

async function state(page) {
  return page.evaluate(() => window.__QUADRO_TEST_STATE__)
}

async function clickControl(page, key) {
  const point = await page.evaluate(key => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls[key]
    if (!rect) return null
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  }, key)
  assert.ok(point, `missing control: ${key}`)
  await page.mouse.click(point.x, point.y)
  await page.waitForTimeout(160)
}

async function clickWorldPoint(page, qdfPoint) {
  const app = await state(page)
  const bounds = app.controls.viewport
  const viewport = {
    left: bounds.left,
    top: bounds.top,
    width: bounds.right - bounds.left,
    height: bounds.bottom - bounds.top,
  }
  const logical = project(viewport, cameraFor(viewport), qdfPoint)
  const point = await page.evaluate(logical => {
    const app = window.__QUADRO_TEST_STATE__
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    return {
      x: bounds.left + logical.x * app.pixelsPerPoint * bounds.width / canvas.width,
      y: bounds.top + logical.y * app.pixelsPerPoint * bounds.height / canvas.height,
    }
  }, logical)
  await page.mouse.click(point.x, point.y)
  await page.waitForTimeout(180)
}

async function controlKey(page, key) {
  await page.keyboard.down('Control')
  await page.waitForTimeout(40)
  await page.keyboard.down(key)
  await page.waitForTimeout(80)
  await page.keyboard.up(key)
  await page.keyboard.up('Control')
  await page.waitForTimeout(180)
}

async function testKeyboardShortcuts() {
  const info = await openPage()
  try {
    const { page, errors } = info
    await clickWorldPoint(page, [0, 0, 0])
    assert.equal((await state(page)).selectedId, 'c_origin')
    await clickControl(page, 'viewport:arrow:+X')
    const created = await state(page)
    assert.equal(created.design.tubes.length, 1)
    const tubeId = created.design.tubes[0].id
    await clickWorldPoint(page, [200, 0, 0])
    assert.equal((await state(page)).selectedId, tubeId)
    await page.keyboard.press('Delete')
    await page.waitForFunction(() => window.__QUADRO_TEST_STATE__.design.tubes.length === 0)
    await controlKey(page, 'z')
    await page.waitForFunction(() => window.__QUADRO_TEST_STATE__.design.tubes.length === 1)
    await clickWorldPoint(page, [200, 0, 0])
    await page.keyboard.press('Backspace')
    await page.waitForFunction(() => window.__QUADRO_TEST_STATE__.design.tubes.length === 0)
    await controlKey(page, 'z')
    await page.waitForFunction(() => window.__QUADRO_TEST_STATE__.design.tubes.length === 1)
    await controlKey(page, 'y')
    await page.waitForFunction(() => window.__QUADRO_TEST_STATE__.design.tubes.length === 0)

    await clickControl(page, 'file:clear')
    assert.ok((await state(page)).controls['dialog:clear-confirm'])
    await page.keyboard.press('Escape')
    await page.waitForFunction(
      () => !window.__QUADRO_TEST_STATE__.controls['dialog:clear-confirm'],
    )
    assert.deepEqual(errors, [])
  } finally {
    await info.context.close()
  }
}

async function testMalformedImportAndQdfImport() {
  const info = await openPage()
  try {
    const { page, errors } = info
    const before = (await state(page)).design
    let chooserPromise = page.waitForEvent('filechooser')
    await clickControl(page, 'file:import')
    let chooser = await chooserPromise
    await chooser.setFiles({
      name: 'broken.json',
      mimeType: 'application/json',
      buffer: Buffer.from('{not valid json'),
    })
    await page.waitForFunction(
      () => /Import failed/i.test(window.__QUADRO_TEST_STATE__.toast ?? ''),
    )
    assert.deepEqual((await state(page)).design, before)

    chooserPromise = page.waitForEvent('filechooser')
    await clickControl(page, 'file:import')
    chooser = await chooserPromise
    const qdf = readFileSync(resolve(repoRoot, 'tests/ui/fixtures/a0128.qdf'))
    await chooser.setFiles({
      name: 'a0128.qdf',
      mimeType: 'text/plain',
      buffer: qdf,
    })
    await page.waitForFunction(
      () => window.__QUADRO_TEST_STATE__.design.tubes.length === 63
        && window.__QUADRO_TEST_STATE__.design.connectors.length === 38,
    )
    assert.match((await state(page)).toast, /Imported a0128\.qdf/)
    assert.deepEqual(errors, [])
  } finally {
    await info.context.close()
  }
}

async function testPersistenceAcrossReload() {
  const info = await openPage()
  try {
    const { page, errors } = info
    await clickControl(page, 'color:green')
    await clickControl(page, 'length:15')
    await clickWorldPoint(page, [0, 0, 0])
    await clickControl(page, 'viewport:arrow:+X')
    let current = await state(page)
    assert.equal(current.design.tubes[0].color, 'green')
    assert.equal(current.design.tubes[0].length, 15)
    await page.reload()
    await page.waitForFunction(() => window.__QUADRO_TEST_STATE__?.controls?.viewport)
    current = await state(page)
    assert.equal(current.design.tubes.length, 1)
    assert.equal(current.design.tubes[0].color, 'green')
    assert.equal(current.design.tubes[0].length, 15)
    assert.equal(current.selectedColor, 'green')
    assert.equal(current.selectedLength, 15)
    assert.deepEqual(errors, [])
  } finally {
    await info.context.close()
  }
}

async function download(page, control) {
  const pending = page.waitForEvent('download')
  await clickControl(page, control)
  return pending
}

async function testFullFidelityExport() {
  const saved = JSON.parse(
    readFileSync(resolve(repoRoot, 'tests/ui/fixtures/rich.json'), 'utf8'),
  )
  const info = await openPage({ savedState: saved })
  try {
    const { page, errors } = info
    const current = await state(page)
    const jsonDownload = await download(page, 'file:export-json')
    const json = JSON.parse(readFileSync(await jsonDownload.path(), 'utf8'))
    assert.deepEqual(json, current.design)

    const qdfDownload = await download(page, 'file:export-qdf')
    const qdf = readFileSync(await qdfDownload.path(), 'utf8')
    assert.match(qdf, /tube2\{/)
    assert.match(qdf, /connector3\{/)
    assert.doesNotMatch(qdf, /material3\{[^}]*"panel"/)
    assert.deepEqual(errors, [])
  } finally {
    await info.context.close()
  }
}

async function testLanguageAndAccessibility() {
  const info = await openPage()
  try {
    const { page, errors } = info
    let snapshot = await page.evaluate(() => {
      const root = document.getElementById('quadro-a11y')
      return {
        text: root?.textContent ?? '',
        buttons: [...(root?.querySelectorAll('button') ?? [])].map(button => ({
          label: button.textContent,
          disabled: button.disabled,
        })),
      }
    })
    assert.match(snapshot.text, /Undo/)
    assert.ok(snapshot.buttons.some(button => button.label.includes('Undo') && button.disabled))

    await clickControl(page, 'layout:language')
    assert.equal((await state(page)).language, 'zh')
    snapshot = await page.evaluate(() => {
      const root = document.getElementById('quadro-a11y')
      return {
        text: root?.textContent ?? '',
        buttons: [...(root?.querySelectorAll('button') ?? [])].map(button => ({
          label: button.textContent,
          disabled: button.disabled,
        })),
      }
    })
    assert.match(snapshot.text, /撤销/)
    assert.match(snapshot.text, /重做/)
    assert.ok(snapshot.buttons.some(button => button.label.includes('撤销')))
    await clickControl(page, 'layout:language')
    assert.equal((await state(page)).language, 'en')
    assert.deepEqual(errors, [])
  } finally {
    await info.context.close()
  }
}

try {
  await testKeyboardShortcuts()
  console.log('keyboard shortcuts: PASS')
  await testMalformedImportAndQdfImport()
  console.log('import errors and QDF: PASS')
  await testPersistenceAcrossReload()
  console.log('reload persistence: PASS')
  await testFullFidelityExport()
  console.log('JSON/QDF export fidelity: PASS')
  await testLanguageAndAccessibility()
  console.log('language and accessibility: PASS')
  console.log('Rust browser regression gaps: PASS')
} finally {
  await browser.close()
}
