import assert from 'node:assert/strict'
import test from 'node:test'
import { Script } from 'node:vm'
import { readFileSync } from 'node:fs'
import ts from 'typescript'

const source = readFileSync(new URL('../src/welcome.ts', import.meta.url), 'utf8').replace('export function', 'function')
const script = new Script(ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText)

function fixture(storage = new Map(), restricted = false) {
  let close, shown = 0, removed = 0, focused = 0
  class Element {}
  const previous = new Element()
  Object.assign(previous, { isConnected: true, closest: () => null, focus: () => focused++ })
  const dialog = {
    setAttribute() {}, addEventListener(name, cb) { if (name === 'close') close = cb },
    showModal() { shown++ }, remove() { removed++ },
  }
  const context = {
    HTMLElement: Element,
    sessionStorage: {
      getItem(key) { if (restricted) throw Error('blocked'); return storage.get(key) },
      setItem(key, value) { storage.set(key, value) },
    },
    document: { activeElement: previous, createElement: () => dialog, body: { append() {} } },
  }
  script.runInNewContext(context)
  return { context, dialog, previous, close: () => close(), counts: () => ({ shown, removed, focused }) }
}

test('native welcome is shown once per session, removed on Escape/close and restores focus', () => {
  const storage = new Map()
  const app = fixture(storage)
  app.context.showLowSpecsWelcome()
  app.context.showLowSpecsWelcome()
  assert.equal(app.counts().shown, 1)
  assert.match(app.dialog.innerHTML, /<h1[^>]*>VODKA LOW SPECS 0.9<\/h1>/)
  assert.match(app.dialog.innerHTML, /method="dialog"/)
  assert.match(app.dialog.innerHTML, /autofocus/)
  app.close()
  assert.deepEqual(app.counts(), { shown: 1, removed: 1, focused: 1 })
  const reload = fixture(storage)
  reload.context.showLowSpecsWelcome()
  assert.equal(reload.counts().shown, 0)
})

test('restricted storage still works, and closing never focuses a detached control', () => {
  const app = fixture(new Map(), true)
  app.context.showLowSpecsWelcome()
  app.context.showLowSpecsWelcome()
  app.previous.isConnected = false
  app.close()
  assert.deepEqual(app.counts(), { shown: 1, removed: 1, focused: 0 })
})
