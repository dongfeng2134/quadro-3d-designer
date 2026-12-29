import assert from 'node:assert/strict'
import { chromium, firefox, webkit } from '@playwright/test'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const engines = [
  ['chromium', chromium],
  ['firefox', firefox],
  ['webkit', webkit],
]

for (const [name, engine] of engines) {
  const browser = await engine.launch({ headless: true })
  try {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } })
    const page = await context.newPage()
    const pageErrors = []
    page.on('pageerror', error => pageErrors.push(error.message))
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
    await page.evaluate(() => {
      const button = [...document.querySelectorAll('#quadro-a11y button')]
        .find(item => ['red', '红'].includes(item.textContent))
      if (!button) throw new Error('accessible red button missing')
      button.click()
    })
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
