import assert from 'node:assert/strict'
import test from 'node:test'
import { rtx40Note } from '../src/rtx-support.ts'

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
