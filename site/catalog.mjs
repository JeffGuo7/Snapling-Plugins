import {tags, copy} from './strings.mjs'
import {display, filename, groups, modes, index, select, verify, draft} from './model.mjs'

const $ = selector => document.querySelector(selector)
const repo = 'https://github.com/JeffGuo7/Snapling-Plugins'
const releases = 'https://github.com/JeffGuo7/Snapling/releases/latest'
const dialog = $('#dialog'), body = $('#body'), field = $('#search')
const params = new URL(location.href).searchParams
let preferred
try { preferred = localStorage.getItem('snapling-lang') } catch {}
const browser = tags.find(code => code.startsWith(navigator.language.split('-')[0]))
let lang = [params.get('lang'), preferred, browser, 'en-US'].find(code => tags.includes(code))
let plugins = [], loaded = false, selection, generation = 0, toastTimer, draftGeneration = 0
const state = {mode: 'all', group: 'all', query: '', page: 1, id: ''}

function t(key, ...args) {
  return copy[key][tags.indexOf(lang)].replace(/\{(\d+)\}/g, (_, i) => args[i])
}

function node(tag, text, cls) {
  const el = document.createElement(tag)
  if (text != null) el.textContent = text
  if (cls) el.className = cls
  return el
}

function icon(id) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  const use = document.createElementNS(svg.namespaceURI, 'use')
  svg.setAttribute('aria-hidden', 'true')
  use.setAttribute('href', '#i-' + id)
  svg.append(use)
  return svg
}

function button(text, click, cls, symbol) {
  const b = node('button', text, cls)
  b.type = 'button'
  b.addEventListener('click', click)
  if (symbol) b.prepend(icon(symbol))
  return b
}

function link(text, href, cls = 'link') {
  const anchor = node('a', text, cls)
  anchor.href = href
  anchor.target = '_blank'
  anchor.rel = 'noopener noreferrer'
  anchor.append(icon('external'))
  return anchor
}

function label(el, text) {
  el.setAttribute('aria-label', text)
  return el
}

function localize() {
  document.documentElement.lang = lang
  document.title = t('title') + ' · ' + t('name')
  for (const el of document.querySelectorAll('[data-t]')) el.textContent = t(el.dataset.t)
  $('.brand').href = 'https://jeffguo7.github.io/Snapling/' + lang.split('-')[0] + '/'
  $('#lang').value = lang
  $('#current-lang').textContent = lang === 'en-US' ? 'English' : $('#lang').selectedOptions[0].textContent
  field.placeholder = t('search')
  label(field, t('search'))
  label($('#source'), t('authorFilter'))
  label($('#filters'), t('categories'))
  for (const id of ['close', 'clear', 'pages']) label($('#' + id), t(id === 'pages' ? 'page' : id))
}

function inform(message) {
  clearTimeout(toastTimer)
  const target = dialog.open ? $('#dialog-note') : $('#toast')
  target.hidden = false
  target.textContent = message
  toastTimer = setTimeout(() => {
    target.textContent = ''
    if (target.id === 'toast') target.hidden = true
  }, 4500)
}

// Keep search text in the fragment. A link to an individual plugin omits
// the search, filters and page, including when opened from a shared device.
function url(detailOnly = false) {
  const href = new URL(location.pathname, location.origin)
  href.searchParams.set('lang', lang)
  const hash = new URLSearchParams()
  if (!detailOnly) {
    if (state.mode !== 'all') hash.set('mode', state.mode)
    if (state.group !== 'all') hash.set('group', state.group)
    if (state.query) hash.set('q', state.query)
    if (state.page > 1) hash.set('page', state.page)
  }
  if (state.id) hash.set('id', state.id)
  href.hash = hash.toString()
  return href.href
}

function restore() {
  const args = new URLSearchParams(location.hash.slice(1))
  const requested = new URLSearchParams(location.search).get('lang')
  if (tags.includes(requested)) lang = requested
  state.group = groups.includes(args.get('group')) ? args.get('group') : 'all'
  state.mode = modes.includes(args.get('mode')) ? args.get('mode') : 'all'
  state.query = (args.get('q') || '').slice(0, 120)
  state.page = Number(args.get('page') || 1)
  state.id = args.get('id') || ''
  field.value = state.query
  localize()
  if (!loaded) return
  render()
  const plugin = plugins.find(p => p.id === state.id)
  if (plugin) details(plugin)
  else {
    if (dialog.open) dialog.close()
    if (state.id) {
      state.id = ''
      inform(t('missing'))
    }
  }
  history.replaceState(history.state, '', url())
}

function update(changes, push = true) {
  Object.assign(state, {page: 1}, changes)
  render()
  history[push ? 'pushState' : 'replaceState'](null, '', url())
}

function showDialog(...nodes) {
  generation++
  body.replaceChildren(...nodes)
  $('#dialog-note').textContent = ''
  $('#toast').hidden = true
  if (!dialog.open) dialog.showModal()
  dialog.scrollTop = 0
  return generation
}

function heading(text) {
  const h = node('h2', text)
  h.id = 'dialog-title'
  return h
}

function actions(...children) {
  const box = node('div', null, 'actions')
  box.append(...children)
  return box
}

async function copyText(text, target) {
  try {
    await navigator.clipboard.writeText(text)
    inform(t('copied'))
  } catch {
    if (!dialog.open) return
    if (!target) {
      target = node('textarea')
      target.value = text
      target.readOnly = true
      label(target, t('copy'))
      body.append(target)
    }
    target.focus()
    target.select()
    inform(t('manual'))
  }
}

function identity(item, big = false) {
  const el = node('div', null, 'identity')
  const image = node('img')
  image.alt = ''
  image.width = image.height = big ? 54 : 48
  image.src = './site/icons/' + item.icon + '.svg'
  const content = node('div')
  const value = display(item, lang)
  let title
  if (big) title = heading(value.name)
  else {
    title = node('h3')
    const open = button(value.name, () => {
      state.id = item.id
      history.pushState({plugin: item.id}, '', url())
      details(item)
    }, 'detail')
    open.title = value.name
    title.append(open)
  }
  const permission = node('span', t(item.mode), 'permission')
  permission.prepend(icon(item.mode))
  content.append(title, permission)
  el.append(image, content)
  return el
}

async function verified(item) {
  const response = await fetch('./' + item.file, {credentials: 'omit', redirect: 'error', cache: 'no-cache'})
  if (!response.ok) throw Error('HTTP ' + response.status)
  return verify(item, await response.arrayBuffer())
}

function download(item, cls = 'download', preview, old = false) {
  const title = t(old ? 'compatible' : 'download')
  const b = button(title, async () => {
    b.disabled = true
    b.textContent = t('verify')
    try {
      const {bytes} = await (preview || verified(item))
      const address = URL.createObjectURL(new Blob([bytes], {type: 'application/octet-stream'}))
      const a = node('a')
      a.href = address
      a.download = old ? item.id + '-0.8.snapling' : filename(item.id)
      document.body.append(a)
      a.click()
      a.remove()
      setTimeout(() => URL.revokeObjectURL(address), 60000)
      inform(t('checked'))
    } catch {
      inform(t('failed'))
    } finally {
      b.disabled = false
      b.replaceChildren(icon('download'), title)
    }
  }, cls, 'download')
  return label(b, title + ' ' + display(item, lang).name)
}

function card(item) {
  const el = node('article', null, 'card')
  const text = display(item, lang).description
  const summary = node('p', null, 'description')
  // Keep short clauses together when a translated caption wraps.
  for (const part of text.split(/(?<=[，。])/u)) {
    summary.append(node('span', part))
  }
  summary.title = text
  const foot = node('div', null, 'foot')
  const credit = node('span', item.group === 'official' ? t('official') : item.author, 'credit')
  credit.append(node('b', '·'), 'v' + item.version)
  foot.append(credit, download(item))
  el.append(identity(item), summary, foot)
  return el
}

function pair(list, key, value) {
  const dd = node('dd')
  dd.append(value)
  list.append(node('dt', key), dd)
}

async function details(item) {
  const value = display(item, lang)
  const info = node('dl')
  pair(info, t('version'), 'Snapling ' + item.minVersion + '+ ' + (item.mode === 'steps' ? '' : '· Windows'))
  pair(info, t('author'), item.author + ' · ' + t(item.group))
  pair(info, t('license'), item.license)
  pair(info, 'ID', item.id + ' · v' + item.version)
  if (item.aliases.length) pair(info, t('keywords'), item.aliases.join(' · '))
  const content = node('div')
  const privacy = node('p', t('privacy-' + item.mode))
  const preview = verified(item)
  const action = actions(download(item, 'primary', preview), button(t('copy'), () => copyText(url(true)), 'plain', 'copy'),
    link(t('more'), repo + '/tree/main/' + item.file.slice(0, item.file.lastIndexOf('/'))))
  const id = showDialog(identity(item, true), node('p', value.description), action,
    node('h3', t('privacy')), privacy, content, info)
  content.append(node('p', t('loading'), 'note'))
  try {
    const {data, text} = await preview
    if (id !== generation || !dialog.open) return
    content.replaceChildren()
    if (item.mode === 'steps') {
      content.append(node('h3', t('example')), node('pre', data.example.input + '\n→ ' + data.example.output))
    } else if (item.mode === 'prompt') {
      content.append(node('h3', t('instruction')), node('pre', data.prompt))
    } else {
      content.append(node('h3', t('how')), node('p', t('lanHelp')))
    }
    const raw = node('details')
    raw.append(node('summary', t('manifest')), node('pre', item.sha256 + '\n\n' + text))
    content.append(raw)
    if (item.legacy) {
      const {file, bytes, sha256} = item.legacy
      const old = {...item, file, bytes, sha256}
      const foot = actions(download(old, 'link compatible', null, true))
      foot.append(node('span', t('compatHint'), 'note'))
      content.append(foot)
      raw.append(node('pre', '0.8.0 · SHA-256\n' + sha256))
    }
  } catch {
    if (id === generation && dialog.open) {
      action.firstElementChild.disabled = true
      content.replaceChildren(node('p', t('failed'), 'note warning'))
    }
  }
}

function install() {
  const list = node('ol')
  for (const key of ['intro1', 'intro2', 'intro3']) list.append(node('li', t(key)))
  showDialog(heading(t('how')), list, actions(link(t('app'), releases, 'primary'),
    link(t('legacy'), repo + '/tree/main/legacy')))
}

function contribute() {
  const file = node('input')
  file.type = 'file'
  file.accept = '.snapling'
  file.hidden = true
  const name = node('span', t('noFile'))
  const picker = button(t('pick'), () => file.click(), 'plain', 'plus')
  const content = node('div')
  const id = showDialog(heading(t('contribute')), node('h3', t('preview')), node('p', t('previewHint')),
    actions(file, picker, name), content, node('h3', t('other')),
    actions(link(t('pr'), repo + '/blob/main/CONTRIBUTING.md')),
    actions(link(t('suggest'), repo + '/issues/new?template=recommend.yml')))
  file.addEventListener('change', async () => {
    const selected = file.files[0], job = ++draftGeneration
    if (!selected) return
    name.textContent = selected.name
    content.replaceChildren()
    try {
      if (selected.size > 32768) throw Error('Size')
      const result = draft(selected.name, await selected.arrayBuffer())
      if (id !== generation || job !== draftGeneration) return
      const area = label(node('textarea'), t('draft'))
      area.value = result.text
      area.readOnly = true
      area.spellcheck = false
      const conflict = plugins.some(p => p.id === result.id)
      if (conflict) content.append(node('p', t('conflict'), 'note warning'))
      content.append(node('h3', t('draft')), area, node('p', t('review'), 'note'),
        actions(button(t('copyDraft'), () => copyText(area.value, area), 'primary', 'copy'),
          link(t('openIssue'), repo + '/issues/new?template=submit.yml')))
    } catch {
      if (id === generation && job === draftGeneration) content.append(node('p', t('previewFail'), 'note warning'))
    }
  })
}

function turn(page) {
  if (!selection || page === state.page || page < 1 || page > selection.pages) return
  const focus = $('#pages').contains(document.activeElement)
  update({page})
  if (focus) $('#pages [aria-current=page]')?.focus({preventScroll:true})
  if ($('.filterbar').getBoundingClientRect().top < 0) $('.filterbar').scrollIntoView({block:'start'})
}

function render() {
  $('#source').value = state.group
  $('#source-label').textContent = $('#source').selectedOptions[0].textContent
  $('#clear').hidden = !field.value
  if (!loaded) return
  selection = select(plugins, state)
  const {counts, current, pages, total, rows} = selection
  state.page = current
  const filters = $('#filters')
  modes.forEach((mode, i) => {
    let b = filters.children[i]
    if (!b) {
      b = button('', () => update({mode}))
      filters.append(b)
    }
    b.replaceChildren(t(mode), node('span', String(counts[i]), 'count'))
    b.setAttribute('aria-pressed', String(mode === state.mode))
  })
  $('#status').textContent = t('results', total, current, pages)
  $('#grid').replaceChildren(...rows.map(card))
  $('#grid').setAttribute('aria-busy', 'false')
  $('#empty').hidden = !!total
  if (!total) {
    $('#empty h2').textContent = t('missing')
    $('#empty p').textContent = t(state.group === 'community' && !plugins.some(p => p.group === 'community') ? 'noCommunity' : 'noHits')
    $('#empty button').textContent = t('reset')
    $('#empty button').onclick = () => {
      field.value = ''
      update({query:'', mode:'all', group:'all'})
      field.focus()
    }
  }
  const nav = $('#pages')
  nav.replaceChildren()
  if (pages < 2) return
  const arrow = dir => {
    const b = label(button(null, () => turn(current + dir), '', 'arrow'), t(dir < 0 ? 'previous' : 'next'))
    b.disabled = current + dir < 1 || current + dir > pages
    nav.append(b)
  }
  arrow(-1)
  const start = Math.max(1, Math.min(current - 2, pages - 4))
  for (let i = start; i <= Math.min(pages, start + 4); i++) {
    const b = button(String(i), () => turn(i))
    if (i === current) b.setAttribute('aria-current', 'page')
    nav.append(b)
  }
  arrow(1)
}

$('#lang').onchange = e => {
  lang = e.target.value
  try { localStorage.setItem('snapling-lang', lang) } catch {}
  localize()
  update({page:state.page}, false)
  if (!loaded) load()
}
$('#source').onchange = e => update({group:e.target.value})
$('#submit').onclick = contribute
$('#install').onclick = install
field.oninput = () => update({query:field.value}, false)
$('#clear').onclick = () => {
  field.value = ''
  field.oninput()
  field.focus()
}
$('#close').onclick = () => dialog.close()
dialog.addEventListener('click', e => {
  if (e.target !== dialog) return
  const r = dialog.getBoundingClientRect()
  if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) dialog.close()
})
dialog.addEventListener('close', () => {
  if (dialog.open) return
  generation++
  body.replaceChildren()
  if (state.id) {
    const back = history.state?.plugin === state.id
    state.id = ''
    if (back) history.back()
    else history.replaceState(null, '', url())
  }
})
window.addEventListener('popstate', restore)
document.addEventListener('keydown', e => {
  if (dialog.open || e.isComposing || e.ctrlKey || e.metaKey || e.altKey || e.target instanceof HTMLSelectElement) return
  if (e.target === field) return
  if (e.key === '/') {
    e.preventDefault()
    field.focus()
    field.select()
  } else if (selection?.pages > 1 && (e.key === 'PageUp' || e.key === 'PageDown')) {
    e.preventDefault()
    turn(state.page + (e.key === 'PageUp' ? -1 : 1))
  }
})

let request = 0
async function load() {
  const current = ++request
  $('#empty').hidden = true
  $('#status').textContent = t('loading')
  try {
    const response = await fetch('./catalog.json', {credentials:'omit', cache:'no-cache'})
    if (!response.ok) throw Error('Catalog')
    const data = await response.json()
    if (current !== request) return
    if (data.schema !== 1) throw Error('Schema')
    plugins = index(data.plugins)
    loaded = true
    restore()
  } catch {
    if (current !== request) return
    $('#grid').setAttribute('aria-busy', 'false')
    $('#status').textContent = t('loadError')
    $('#empty').hidden = false
    $('#empty h2').textContent = t('loadError')
    $('#empty p').textContent = t('retryHint')
    $('#empty button').textContent = t('retry')
    $('#empty button').onclick = load
  }
}
restore()
load()
