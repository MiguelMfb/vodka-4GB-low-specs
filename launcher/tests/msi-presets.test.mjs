import assert from 'node:assert/strict'
import { test } from 'node:test'
import { MSI_PRESETS, classifyVramTierLabel, findMsiPreset } from '../src/msi-presets.js'

const GiB = 2 ** 30

test('MSI presets target Native engine with safe 4 GB and 6 GB VRAM caps', () => {
  assert.equal(MSI_PRESETS.length, 3)
  const base4 = findMsiPreset('msi-4gb-base')
  assert.ok(base4)
  assert.equal(base4.launch.engine, 'native')
  assert.equal(base4.launch.console, 'series-s')
  assert.equal(base4.launch.resolution, '1280x720')
  assert.equal(base4.launch.cardBudget, 3200)
  assert.equal(base4.settings.frame_generation, 'off')
  assert.equal(base4.settings.texture_detail, '2 levels down')

  const fg4 = findMsiPreset('msi-4gb-fg2x')
  assert.ok(fg4)
  assert.equal(fg4.launch.useMfgUnlocker, true)
  assert.equal(fg4.settings.frame_generation, '2x')
  assert.equal(fg4.launch.cardBudget, 3200)

  const bal6 = findMsiPreset('msi-6gb-balanced')
  assert.ok(bal6)
  assert.equal(bal6.launch.resolution, '1920x1080')
  assert.equal(bal6.launch.cardBudget, 5120)
})

test('classifyVramTierLabel matches 4 GB, 6 GB, 8 GB, and high-VRAM cards', () => {
  assert.equal(classifyVramTierLabel(undefined).tier, 'unknown')
  assert.equal(classifyVramTierLabel(3.87 * GiB).tier, '4gb')
  assert.equal(classifyVramTierLabel(4 * GiB).tier, '4gb')
  assert.equal(classifyVramTierLabel(6 * GiB).tier, '6gb')
  assert.equal(classifyVramTierLabel(8 * GiB).tier, '8gb')
  assert.equal(classifyVramTierLabel(16 * GiB).tier, 'high')
})
