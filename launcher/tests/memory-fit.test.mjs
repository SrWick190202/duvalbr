import assert from 'node:assert/strict'
import test from 'node:test'
import { memoryFit } from '../src/memory-fit.ts'

const all = { cardGb: 12, budgetGb: 11.05, width: 1920, height: 1080, seriesX: true, upscaler: 'dlss', upscalerMode: 'native', rayReconstruction: 'on', neural: true, frameGeneration: '2x' }
const uhd = { width: 3840, height: 2160 }

test('what was measured on a 12 GB card', () => {
  assert.equal(memoryFit(all).fits, true)
  assert.equal(memoryFit({ ...all, ...uhd }).fits, false)
  assert.equal(memoryFit({ ...all, ...uhd, upscalerMode: 'performance', neural: false }).fits, true)
})

test('a larger card takes all of it, a small one the plain picture', () => {
  assert.equal(memoryFit({ ...all, ...uhd, cardGb: 16, budgetGb: 15 }).fits, true)
  const plain = { ...all, cardGb: 8, budgetGb: 7.1, upscalerMode: 'quality', rayReconstruction: 'off', neural: false, frameGeneration: 'off' }
  assert.equal(memoryFit(plain).fits, true)
  assert.equal(memoryFit({ ...plain, ...uhd }).fits, false)
})

test('without a budget a share of the card counts', () => {
  assert.ok(memoryFit({ ...all, budgetGb: undefined }).hasGb < 12)
})
