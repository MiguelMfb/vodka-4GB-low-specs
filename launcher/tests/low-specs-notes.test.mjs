import assert from 'node:assert/strict'
import test from 'node:test'
import { renderLowSpecsNotes } from '../src/low-specs-notes.ts'

test('home comparison distinguishes implementation facts from unmeasured performance', () => {
 const html = renderLowSpecsNotes()
 assert.match(html, /VODKA 0\.9\.0 normal/)
 assert.match(html, /LOW SPECS 0\.9/)
 assert.equal((html.match(/scope="row"/g) || []).length, 8)
 assert.match(html, /ganancia de FPS[^<]+todavía no está medida/)
 assert.match(html, /33,3 ms/)
 assert.match(html, /no garantiza alcanzarlos/)
 assert.match(html, /mism[oa]s? ajustes/)
 assert.doesNotMatch(html, /<script|onclick=|setInterval|autoplay/i)
})
