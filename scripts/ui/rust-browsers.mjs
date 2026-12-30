import assert from 'node:assert/strict'
import { chromium, firefox, webkit } from '@playwright/test'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const engines = [
  ['chromium', chromium],
  ['firefox', firefox],
  ['webkit', webkit],
]

async function clickVisibleControl(page, key) {
  const point = await page.evaluate(key => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls[key]
    if (!rect) throw new Error(`missing visible control: ${key}`)
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  }, key)
  await page.mouse.click(point.x, point.y)
  await page.waitForTimeout(180)
}

for (const [name, engine] of engines) {
  const browser = await engine.launch({ headless: true })
  try {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } })
    const page = await context.newPage()
    const pageErrors = []
    page.on('pageerror', error => pageErrors.push(error.message))
    page.on('console', message => {
      if (message.type() === 'error') pageErrors.push(message.text())
    })
    await page.addInitScript(() => {
      localStorage.setItem('quadro-lang', 'en')
      localStorage.removeItem('quadro-autosave')
    })
    await page.goto(url)
    await page.waitForFunction(
      () => window.__QUADRO_TEST_STATE__ !== undefined,
      { timeout: 30000 },
    )
    const state = await page.evaluate(() => window.__QUADRO_TEST_STATE__)
    assert.ok(state.controls['viewport:zoom-in'], `${name}: zoom-in missing`)
    assert.ok(state.controls['viewport:zoom-out'], `${name}: zoom-out missing`)
    await clickVisibleControl(page, 'color:red')
    await page.waitForFunction(
      () => window.__QUADRO_TEST_STATE__.selectedColor === 'red',
      { timeout: 5000 },
    )
    assert.deepEqual(pageErrors, [], `${name}: page errors`)
    console.log(`Rust browser ${name}: PASS`)
  } finally {
    await browser.close()
  }
}
