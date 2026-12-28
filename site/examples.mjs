// Browser-only illustrations of the built-in actions, never an interpreter
// for downloaded plugins. Check both the ID and the published example.
const squeeze = value => value.match(/\P{White_Space}+/gu)?.join(' ') ?? ''
const clean = text => !/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u009f\u061c\u200b-\u200f\u2028-\u202e\u2066-\u2069\ufeff\p{Surrogate}]/u.test(text)

// Match the sorted keys in the desktop examples. Refuse imprecise integers
// instead of returning a rounded value as the result of a formatting example.
function format(text, pretty) {
  const value = JSON.parse(text)
  const nl = pretty ? '\n' : ''
  function write(v, depth) {
    if (depth > 64 || typeof v === 'number' &&
        (!Number.isFinite(v) || Number.isInteger(v) && !Number.isSafeInteger(v))) throw Error('json')
    if (!v || typeof v !== 'object') return JSON.stringify(v)
    const array = Array.isArray(v)
    const [left, right] = array ? ['[', ']'] : ['{', '}']
    const keys = Object.keys(v)
    if (!keys.length) return left + right
    if (!array) keys.sort()
    const indent = pretty ? '  '.repeat(depth) : ''
    const sep = nl + indent + (pretty ? '  ' : '')
    const fields = keys.map(key => (array ? '' : JSON.stringify(key) + (pretty ? ': ' : ':')) + write(v[key], depth + 1))
    return left + sep + fields.join(',' + sep) + nl + indent + right
  }
  return write(value, 0)
}

// Keep these transformations aligned with the single-line desktop input.
const entities = {'&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;'}
const fullWidth = c => String.fromCharCode(c.charCodeAt(0) + 0xfee0)
const halfWidth = c => String.fromCharCode(c.charCodeAt(0) - 0xfee0)

const examples = new Map([
  ['studio.list-lines', text => squeeze(text).replace(/ ?[,，、;；|｜] ?/g, '\n')],
  ['studio.filename', text => squeeze(text).replace(/[\\/:*?"<>|]/g, fullWidth)],
  ['studio.halfwidth-numbers', text => text.replace(/[０-９＋－，．％／]/g, halfWidth)],
  ['studio.html-escape', text => text.replace(/[&<>"']/g, c => entities[c])],
  ['studio.character-count', text => String([...text].length)],
  ['studio.tidy-space', squeeze],
  ['example.slug', text => squeeze(text).toLowerCase().replaceAll(' ', '-')],
  ['shopdesk.new-product-title', text => '【新品】 ' + squeeze(text).toUpperCase()],
  ['studio.url-encode', text => encodeURIComponent(text).replace(/[!'()*]/g,
    c => '%' + c.charCodeAt(0).toString(16).toUpperCase())],
  ['studio.url-decode', decodeURIComponent],
  ['example.json', text => format(text, true)],
  ['studio.json-minify', text => format(text, false)]
])

export function canTry(item) {
  return item.group === 'official' && item.mode === 'steps' && examples.has(item.id)
}

export function exampleFor(item, example) {
  if (!canTry(item)) return null
  const run = examples.get(item.id)
  const tryText = text => {
    if (!clean(text) || [...text].length > 4096) return {error:'plainText'}
    if (!text) return {result:''}
    try {
      const result = run(text)
      if (!clean(result) || [...result].length > 16384) return {error:'limit'}
      return {result}
    } catch {
      return {error:item.id === 'studio.url-decode' ? 'invalidUrl' : 'invalidJson'}
    }
  }
  return tryText(example.input).result === example.output ? tryText : null
}
