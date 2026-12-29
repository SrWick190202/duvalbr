// Writes the words of the in-game panels (F9, F10, alerts), one file for each language of the launcher:
//   node scripts/overlay-words.mjs [--check]
// The words are the launcher's own translations of the same English texts, and scripts/overlay-words/<language>.txt, which wins.
// The panels look an English text up in crates/larp-gpu/src/overlay/words/<language>.txt (words.rs): "English<tab>translation".
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const out = join(root, 'crates/larp-gpu/src/overlay/words')
const SOURCES = [
  'native/crates/larp-game/src/settings.rs',
  'native/crates/duvalbr-pc/src/panels/duvalbr/menu.rs',
  'native/crates/duvalbr-pc/src/panels/duvalbr/controls.rs',
  'native/crates/duvalbr-input/src/mnk.rs',
  'crates/larp-hle/src/settings.rs',
  'crates/larp-hle/src/settings/menu.rs',
  'crates/larp-hle/src/mnk.rs',
  'crates/larp-gpu/src/overlay/advisor.rs',
  'crates/larp-gpu/src/overlay/duvalbr_ui.rs',
  'crates/larp-gpu/src/overlay/duvalbr_perf.rs',
]

/** The texts a source file has between quotes, its tests left out. */
function texts(file) {
  const path = join(root, file)
  if (!existsSync(path)) return []
  let code = readFileSync(path, 'utf8')
  const tests = code.search(/#\[cfg\(test\)\]\s*mod /)
  if (tests > 0) code = code.slice(0, tests)
  code = code.replace(/^\s*\/\/.*$/gm, '')
  return [...code.matchAll(/"((?:[^"\\]|\\[\s\S])*)"/g)]
    .map(m => m[1].replace(/\\\r?\n\s*/g, '').replaceAll('\\"', '"').replaceAll('\\\\', '\\').replace(/\s+/g, ' ').trim())
    .filter(text => /\p{L}/u.test(text) && !/^LARP_|^[a-z0-9]+_[a-z0-9_]+$/.test(text))
}

function catalog(path) {
  if (!existsSync(path)) return {}
  const code = readFileSync(path, 'utf8')
  const at = code.indexOf('{', code.indexOf('export default'))
  return (0, eval)(`(${code.slice(at, code.lastIndexOf('}') + 1)})`)
}

const sources = new Set(SOURCES.flatMap(texts))
const problems = []

function own(tag) {
  const path = join(root, 'scripts/overlay-words', `${tag}.txt`)
  const table = new Map()
  if (!existsSync(path)) return table
  for (const line of readFileSync(path, 'utf8').split(/\r?\n/)) {
    if (!line || line.startsWith('#')) continue
    const [key, text, more] = line.split('\t')
    if (!text || more !== undefined) { problems.push(`${tag}: not "English<tab>translation": ${line}`); continue }
    if (!key.endsWith('…')) { table.set(key, text); continue }
    const found = [...sources].filter(s => s.startsWith(key.slice(0, -1)))
    if (!found.length) problems.push(`${tag}: no text of the panels begins so: ${key}`)
    for (const full of found) table.set(full, text)
  }
  return table
}

const launcher = join(root, 'launcher/src/locales')
const tags = readdirSync(join(launcher, 'duvalbr')).filter(f => f.endsWith('.ts')).map(f => f.slice(0, -3)).sort()
const check = process.argv.includes('--check')
mkdirSync(out, { recursive: true })
for (const tag of tags) {
  const words = { ...catalog(join(launcher, `${tag}.ts`)), ...catalog(join(launcher, 'duvalbr', `${tag}.ts`)) }
  const table = new Map()
  for (const text of sources) if (Object.hasOwn(words, text) && !/\{\d+\}/.test(text)) table.set(text, words[text])
  // European Portuguese has Brazil's words for what only that list has: nearer than English.
  if (tag === 'pt-PT') for (const [key, text] of own('pt-BR')) if (!table.has(key)) table.set(key, text)
  for (const [key, text] of own(tag)) table.set(key, text)
  const lines = [...table].filter(([key, text]) => key !== text || key.length > 60).sort(([a], [b]) => (a < b ? -1 : 1))
  const body = lines.map(([key, text]) => `${key}\t${text.replace(/\s+/g, ' ')}\n`).join('')
  const path = join(out, `${tag}.txt`)
  if (check) { if (!existsSync(path) || readFileSync(path, 'utf8').replaceAll('\r\n', '\n') !== body) problems.push(`${tag}: run node scripts/overlay-words.mjs`) }
  else writeFileSync(path, body)
  console.log(tag.padEnd(6), String(lines.length).padStart(4), 'texts')
}
for (const problem of problems) console.error(problem)
process.exitCode = problems.length ? 1 : 0
