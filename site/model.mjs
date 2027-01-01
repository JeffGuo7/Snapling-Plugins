import {release} from './strings.mjs?v=17'
export const modes = ['all', 'steps', 'prompt', 'lan-transfer', 'inventory-check', 'actions']
export const groups = ['all', 'official', 'community']
export const pageSize = 6
export const sessionTools = ["file-search","recent-shots","clip-shelf"]
export const windows = ["voiceover","pdf-tools","batch-images","batch-rename","qr-code","text-diff",...sessionTools]
const category = item => windows.includes(item.mode) ? 'steps' : item.mode
const picks = ['studio.voiceover','example.order-check','example.media-lab','example.codes','example.stock-check','example.reports',...windows.filter(k => k !== 'voiceover').map(k => 'studio.' + k), 'studio.lan-transfer', 'shopdesk.inventory-check', 'studio.list-lines', 'studio.action-items',
  'studio.filename', 'example.json', 'studio.work-report', 'studio.halfwidth-numbers',
  'studio.code-names', 'studio.html-escape', 'example.polish', 'studio.character-count',
  'example.slug', 'studio.summary', 'studio.url-encode', 'studio.url-decode', 'studio.tidy-space',
  'studio.proofread', 'studio.json-minify', 'shopdesk.new-product-title']

export function display(item, lang) {
  return item.locales?.[lang] || item
}

export function filename(id) {
  return /^[a-z0-9]+(?:-+[a-z0-9]+)*(?:\.[a-z0-9]+(?:-+[a-z0-9]+)*)+$/.test(id)
    ? id + '.snapling' : ''
}

const fold = value => value.normalize('NFKC').toLowerCase().trim()

export function index(plugins) {
  const seen = new Set()
  return plugins.map(item => {
    const {id, mode, group, icon, sha256, bytes, file} = item
    if (typeof id !== 'string' || !filename(id) || id.length > 64 || seen.has(id) ||
        typeof item.version !== 'string' || !/^\d+\.\d+\.\d+$/.test(item.version) ||
        !['0.8.0', '0.9.0', '0.10.0', '0.11.0', '0.14.0', '0.15.0','0.19.0'].includes(item.minVersion) ||
        ((mode === 'actions') !== (item.minVersion === '0.19.0')) ||
        (mode === 'actions' && group !== 'official') ||
        (mode !== 'actions' && (windows.includes(mode) || windows.includes(icon)) && item.minVersion !== (mode==='voiceover' ? '0.15.0' : [mode,icon].some(v=>sessionTools.includes(v)) ? '0.14.0' : '0.11.0')) ||
        ((mode === 'inventory-check' || icon === 'inventory') && !['0.10.0','0.11.0'].includes(item.minVersion)) ||
        (mode === 'lan-transfer' && item.minVersion === '0.8.0') ||
        ((id === 'studio.voiceover' || mode === 'voiceover' || icon === 'voiceover') &&
          !(group==='official' && mode==='voiceover' && icon===mode && id==='studio.voiceover')) ||
        !modes.slice(1).includes(category(item)) || !groups.slice(1).includes(group) ||
        !/^[a-z-]+$/.test(icon) || !/^[a-f0-9]{64}$/.test(sha256) ||
        !Number.isInteger(bytes) || bytes <= 0 || bytes > 32768 ||
        file !== ['plugins', group, id, filename(id)].join('/')) {
      throw Error('Invalid catalog entry')
    }
    if (item.legacy !== undefined) {
      const old = item.legacy
      if (group !== 'official' || item.minVersion === '0.8.0' || !['steps','prompt'].includes(mode) || !old ||
          old.file !== 'legacy/' + id + '-0.8.snapling' ||
          !Number.isInteger(old.bytes) || old.bytes <= 0 || old.bytes > 32768 ||
          !/^[a-f0-9]{64}$/.test(old.sha256)) throw Error('Invalid compatibility file')
    }
    seen.add(id)
    const labels = [item, ...Object.values(item.locales || {})]
    const words = [id, item.author, ...item.aliases, ...labels.flatMap(v => [v.name, v.description])]
    return {...item, searchText: fold(words.join(' ')), order: picks.includes(id) ? picks.indexOf(id) : picks.length}
  }).sort((a, b) => a.order - b.order || a.id.localeCompare(b.id))
}

// A community package can support 0.8 natively. The legacy descriptor is
// only used when there really is a separate, independently verified file.
export function packageFor(item, version) {
  const target = !version || version === 'current' ? release : version
  const minor = Number(target.split('.')[1])
  if (minor >= Number(item.minVersion.split('.')[1])) return item
  if (minor !== 8) return null
  if (!item.legacy) return null
  const {file, bytes, sha256} = item.legacy
  return {...item, file, bytes, sha256, minVersion: '0.8.0', host: 'windows-0.8.0+'}
}

export function select(items, {query = '', group, mode, page, version}) {
  const terms = fold(query).split(/\s+/).filter(Boolean)
  const matching = items.filter(item => packageFor(item, version)
    && (!group || group === 'all' || item.group === group)
    && terms.every(term => item.searchText.includes(term)))
  const counts = modes.map(key => key === 'all' ? matching.length : matching.filter(p => category(p) === key).length)
  const selected = matching.filter(p => !mode || mode === 'all' || category(p) === mode)
  const pages = Math.max(1, Math.ceil(selected.length / pageSize))
  const current = Math.min(pages, Math.max(1, Number.isSafeInteger(page) ? page : 1))
  const start = (current - 1) * pageSize
  return {counts, current, pages, total: selected.length, rows: selected.slice(start, start + pageSize)}
}

export async function verify(item, bytes) {
  if (item.bytes !== bytes.byteLength || bytes.byteLength > 32768) throw Error('Size mismatch')
  const digest = await crypto.subtle.digest('SHA-256', bytes)
  const hash = Array.from(new Uint8Array(digest), b => b.toString(16).padStart(2, '0')).join('')
  if (item.sha256 !== hash) throw Error('Hash mismatch')
  const text = new TextDecoder('utf-8', {fatal: true}).decode(bytes)
  const data = JSON.parse(text)
  if (data.id !== item.id || data.version !== item.version || data.schema !== (item.mode === 'actions' ? 2 : 1)) throw Error('Manifest mismatch')
  if (item.mode === 'actions' && (!Array.isArray(data.actions) || !data.actions.length || data.actions.length > 4 ||
      'steps' in data || 'prompt' in data)) throw Error('Invalid actions')
  if (data.capability !== (['steps','prompt','actions'].includes(item.mode) ? undefined : item.mode)) throw Error('Capability mismatch')
  return {bytes, text, data}
}

// Preview only. Keep the original bytes as text so duplicate keys cannot be
// silently replaced when the draft is copied. CI performs full validation.
export function draft(name, buffer) {
  if (!/\.snapling$/i.test(name) || !buffer.byteLength || buffer.byteLength > 32768) throw Error('Size')
  const text = new TextDecoder('utf-8', {fatal: true}).decode(buffer)
  const data = JSON.parse(text)
  const allowed = ['schema','id','version','name','description','aliases','icon','steps','prompt','capability','example','locales']
  if (!data || data.capability==='voiceover' || data.id==='studio.voiceover' || data.icon==='voiceover' || data.schema !== 1 || typeof data.id !== 'string' || !filename(data.id) || data.id.length > 64 ||
      typeof data.version !== 'string' || !/^\d+\.\d+\.\d+$/.test(data.version) ||
      ![data.name, data.description, data.icon].every(value => typeof value === 'string' && value.trim()) ||
      !Array.isArray(data.aliases) || !data.aliases.every(x => typeof x === 'string') ||
      Object.keys(data).some(k => !allowed.includes(k)) ||
      ['steps', 'prompt', 'capability'].filter(k => Object.hasOwn(data, k)).length !== 1 ||
      'capability' in data && (!['lan-transfer', 'inventory-check', ...windows].includes(data.capability) || 'example' in data) ||
      'steps' in data && (!Array.isArray(data.steps) || !data.example) ||
      'prompt' in data && typeof data.prompt !== 'string' ||
      /[\u061c\u200b-\u200f\u2028-\u202e\u2066-\u2069\ufeff]/u.test(text)) throw Error('Invalid draft')
  const fence = String.fromCharCode(96).repeat(1 + Math.max(2, ...(text.match(/\x60+/g) || []).map(s => s.length)))
  return {id: data.id, text: [data.id + ' v' + data.version, '', fence + 'json', text.trim(), fence].join('\n')}
}
