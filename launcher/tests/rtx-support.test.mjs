import assert from 'node:assert/strict'
import test from 'node:test'
import { adapterBrand, inactiveOnAdapter, nativeRtx50, rtx40Note } from '../src/rtx-support.ts'

test('inactive controls match the per-session options and XeMFG stays available', () => {
  for (const key of ['amdAntiLag', 'amdKeepMemory', 'rdna2ShadowFix', 'amdFoliageFix']) {
    assert.ok(inactiveOnAdapter('nvidia', key, false))
    assert.equal(inactiveOnAdapter('amd', key, false), false)
    assert.equal(inactiveOnAdapter('unknown', key, false), false)
  }
  for (const key of ['dlssInt8', 'rrPreset', 'rrForce', 'useMfgUnlocker', 'fgCamera']) {
    assert.ok(inactiveOnAdapter('amd', key, false))
    assert.equal(inactiveOnAdapter('nvidia', key, false), false)
  }
  assert.equal(inactiveOnAdapter('amd', 'useMfgUnlocker', true), false)
  assert.equal(inactiveOnAdapter('amd', 'frame_generation', false), false)
})

test('DXGI vendor wins over names and unknown cards never default to NVIDIA', () => {
  assert.equal(adapterBrand(null, 0x10de), 'nvidia')
  assert.equal(adapterBrand('RTX 5070', 0x1002), 'amd')
  assert.equal(adapterBrand('Radeon', 0x8086), 'intel')
  assert.equal(adapterBrand('RTX 5070', 0x1414), 'unknown')
  assert.equal(adapterBrand('Radeon RX 6800'), 'amd')
  assert.equal(adapterBrand('RTX4060Ti'), 'nvidia')
  assert.equal(adapterBrand('Intel Arc A770'), 'intel')
  for (const gpu of [null, undefined, '', 'Microsoft Basic Display Adapter']) {
    assert.equal(adapterBrand(gpu), 'unknown')
  }
})

test('RTX 50 uses the native path only for automatic selection', () => {
  const launch = { engine: 'native', mfgUnlocker: '', dlssInt8: 'off', xemfgStandalone: false }
  for (const gpu of ['NVIDIA GeForce RTX 5070', 'rtx5050 Laptop GPU', 'RTX 5070Ti', 'RTX 5090']) {
    assert.ok(nativeRtx50(gpu, launch))
    for (const option of [{engine:'classic'}, {mfgUnlocker:'manual.dll'}, {dlssInt8:'m-int8'}, {xemfgStandalone:true}]) {
      assert.equal(nativeRtx50(gpu, {...launch, ...option}), false)
    }
  }
  for (const gpu of ['', 'RTX 4060', 'RTX 5000 Ada', 'RTX 50700', 'RX 9070', 'RTX PRO 5000']) {
    assert.equal(nativeRtx50(gpu, launch), false)
  }
})

test('RTX 4060 distinguishes supported 2× from experimental neural rendering', () => {
  for (const gpu of ['NVIDIA GeForce RTX 4060', 'RTX4060Ti', 'RTX 4060 Laptop GPU', 'RTX 4070 SUPER']) {
    assert.match(rtx40Note(gpu, 'frame_generation', 'pt-BR'), /2×/)
    assert.match(rtx40Note(gpu, 'neural_rendering', 'pt-BR'), /experimental.*sem suporte oficial.*openNR.*assinatura.*memória/)
    assert.match(rtx40Note(gpu, 'neural_rendering', 'en'), /experimental.*unsigned/)
    assert.equal(rtx40Note(gpu, 'upscaler', 'en'), '')
  }
})

test('the RTX 40 notice stays off unrelated or unknown cards', () => {
  for (const gpu of ['', 'RTX 3060', 'RTX 5070', 'RTX 4000 Ada Generation', 'RX 7600', 'RTX 40600']) {
    assert.equal(rtx40Note(gpu, 'neural_rendering', 'pt-BR'), '')
  }
})
