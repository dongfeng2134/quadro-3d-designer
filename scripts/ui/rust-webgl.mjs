import assert from 'node:assert/strict'
import { chromium } from '@playwright/test'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const browser = await chromium.launch({
  headless: true,
  args: ['--disable-features=WebGPU'],
})

try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 } })
  const page = await context.newPage()
  await page.addInitScript(() => {
    localStorage.setItem('quadro-lang', 'en')
    localStorage.removeItem('quadro-autosave')
  })
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined, { timeout: 20000 })
  const state = await page.evaluate(() => window.__QUADRO_TEST_STATE__)
  assert.equal(state.preview, false)
  assert.ok(state.controls['viewport:zoom-in'])
  assert.ok(state.controls['viewport:zoom-out'])
  assert.equal(await page.locator('canvas').isVisible(), true)
  const green = await page.evaluate(() => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls['color:green']
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  })
  await page.mouse.click(green.x, green.y)
  await page.waitForFunction(
    () => window.__QUADRO_TEST_STATE__.selectedColor === 'green',
  )
  console.log('Rust browser WebGL fallback: PASS')
} finally {
  await browser.close()
}
