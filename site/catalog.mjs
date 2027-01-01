import {tags, copy} from './strings.mjs?v=17'
import {display, filename, groups, sessionTools, windows, modes, index, select, verify, draft, packageFor} from './model.mjs?v=17'
import {canTry, exampleFor} from './examples.mjs?v=17'

const $ = selector => document.querySelector(selector)
const repo = 'https://github.com/JeffGuo7/Snapling-Plugins'
const home = $('.brand').href
const dialog = $('#dialog'), body = $('#body'), field = $('#search')
const params = new URL(location.href).searchParams
let preferred
try { preferred = localStorage.getItem('snapling-lang') } catch {}
const browser = tags.find(code => code.startsWith(navigator.language.split('-')[0]))
let lang = [params.get('lang'), preferred, browser, 'en-US'].find(code => tags.includes(code))
let plugins = [], loaded = false, selection, generation = 0, toastTimer, draftGeneration = 0
const state = {version: 'current', mode: 'all', group: 'all', query: '', page: 1, id: ''}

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
  $('.brand').href = home + lang.split('-')[0] + '/'
  $('#contact').href = $('.brand').href + '#contact'
  for (const el of document.querySelectorAll('.get-app')) el.href = $('.brand').href + '#start'
  label($('#versions'), t('versionFilter'))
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
  if (state.version !== 'current') hash.set('v', state.version)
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

let returnTo
function restore() {
  const args = new URLSearchParams(location.hash.slice(1))
  const requested = new URLSearchParams(location.search).get('lang')
  if (tags.includes(requested)) lang = requested
  const version = args.get('v')
  state.version = ['0.15','0.16','0.17','0.18'].includes(version) ? '0.15'
    : ['0.12','0.13'].includes(version) ? '0.11'
    : ['0.14','0.11','0.10','0.9','0.8'].includes(version) ? version : 'current'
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
    if (dialog.open && dialog.dataset.plugin) dialog.close()
    if (returnTo) {
      const target = [...document.querySelectorAll('.detail')].find(b => b.dataset.id === returnTo)
      const origin = target || field
      origin.focus({preventScroll:true})
      returnTo = null
    }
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
  delete dialog.dataset.plugin
  $('#dialog-note').textContent = ''
  $('#toast').hidden = true
  if (!dialog.open) dialog.showModal()
  dialog.scrollTop = 0
  $('#close').focus({preventScroll:true})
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
  const id = generation
  try {
    await navigator.clipboard.writeText(text)
    if (id === generation && dialog.open) inform(t('copied'))
  } catch {
    if (id !== generation || !dialog.open) return
    if (!target) {
      target = body.querySelector('.manual-copy') || node('textarea', null, 'manual-copy')
      target.value = text
      target.readOnly = true
      label(target, t('copy'))
      body.append(target)
    }
    target.focus()
    if (target.select) target.select()
    else {
      const range = document.createRange()
      range.selectNodeContents(target)
      getSelection().removeAllRanges()
      getSelection().addRange(range)
    }
    inform(t('manual'))
  }
}

function openPlugin(item) {
  returnTo = item.id
  state.id = item.id
  history.pushState({plugin: item.id}, '', url())
  details(item)
}

const artwork = new Set([
  'studio.list-lines', 'studio.filename', 'studio.html-escape', 'studio.halfwidth-numbers',
  'studio.action-items', 'studio.work-report', 'studio.code-names'
])

function identity(item, big = false) {
  const el = node('div', null, 'identity')
  const image = node('img')
  image.alt = ''
  image.width = image.height = big ? 54 : 48
  const glyph = item.group === 'official' && artwork.has(item.id) ? item.id : item.icon
  image.src = './site/icons/' + glyph + '.svg'
  const content = node('div')
  const value = display(item, lang)
  let title
  if (big) title = heading(value.name)
  else {
    title = node('h2')
    const open = button(value.name, () => openPlugin(item), 'detail')
    open.dataset.id = item.id
    open.setAttribute('aria-haspopup', 'dialog')
    open.title = value.name
    label(open, value.name + ' · ' + t(canTry(item) ? 'try' : 'details'))
    title.append(open)
  }
  const kind = windows.includes(item.mode) ? 'steps' : item.mode
  const permission = node('span', t(kind), 'permission')
  permission.prepend(icon(kind))
  content.append(title, permission)
  el.append(image, content)
  if (!big) {
    const more = node('span', t(canTry(item) ? 'try' : 'details'), 'open-hint')
    more.setAttribute('aria-hidden', 'true')
    more.append(icon('arrow'))
    el.append(more)
  }
  return el
}

async function readFile(path, read) {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), 15000)
  try {
    const response = await fetch('./' + path, {
      credentials: 'omit', redirect: 'error', cache: 'no-cache', signal: controller.signal
    })
    if (!response.ok) throw Error('HTTP ' + response.status)
    return await read(response)
  } finally {
    clearTimeout(timer)
  }
}

async function verified(item) {
  return verify(item, await readFile(item.file, r => r.arrayBuffer()))
}

function download(item, cls = 'download', preview, title = t('download')) {
  const old = item.file === item.legacy?.file
  const b = button(title, async () => {
    b.disabled = true
    b.textContent = t('verify')
    try {
      const {bytes} = await (preview || verified(item))
      if (!b.isConnected || (dialog.contains(b) && !dialog.open)) return
      const address = URL.createObjectURL(new Blob([bytes], {type: 'application/octet-stream'}))
      const a = node('a')
      a.href = address
      a.download = old ? item.id + '-0.8.snapling' : filename(item.id)
      document.body.append(a)
      a.click()
      a.remove()
      setTimeout(() => URL.revokeObjectURL(address), 60000)
      inform(t(item.mode === 'voiceover' ? 'manifestChecked' : 'checked'))
    } catch {
      if (b.isConnected) inform(t('failed'))
    } finally {
      b.disabled = false
      b.replaceChildren(icon('download'), title)
    }
  }, cls, 'download')
  b.title = old ? t('forVersion', item.minVersion) : t('needs', item.minVersion)
  return label(b, title + ' ' + display(item, lang).name + ' · ' + b.title)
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
  const pkg = packageFor(item, state.version)
  const old = pkg.file === item.legacy?.file
  const target = pkg.minVersion.replace(/\.0$/, '') + (old ? '' : '+')
  if (item.mode === 'voiceover') {
    const how = button(t('how'), () => openPlugin(item), 'download', 'arrow')
    how.setAttribute('aria-haspopup', 'dialog')
    foot.append(credit, label(how, display(item, lang).name + ' · ' + t('how')))
  } else {
    foot.append(credit, download(pkg, 'download', null, t('download') + ' ' + target))
  }
  el.append(identity(item), summary, foot)
  return el
}

function pair(list, key, value) {
  const dd = node('dd')
  dd.append(value)
  list.append(node('dt', key), dd)
}

function sample(item, data) {
  const run = exampleFor(item, data.example)
  const demo = node('div', null, 'example')
  if (!run) {
    demo.append(node('h3', t('example')), node('pre', data.example.input + '\n→ ' + data.example.output))
    return demo
  }
  const input = label(node('textarea'), t('input'))
  input.id = 'trial'
  input.spellcheck = false
  input.autocomplete = 'off'
  input.setAttribute('autocapitalize', 'off')
  input.setAttribute('autocorrect', 'off')
  const result = label(node('pre'), t('result'))
  result.id = 'output'
  result.tabIndex = 0
  result.setAttribute('role', 'status')
  const copy = button(t('copyResult'), () => copyText(result.textContent, result), 'link', 'copy')
  function change() {
    const {result:text, error} = run(input.value)
    result.textContent = error ? t(error) : text
    result.classList.toggle('warning', Boolean(error))
    input.setAttribute('aria-invalid', String(Boolean(error)))
    copy.disabled = !text
  }
  input.oninput = e => { if (!e.isComposing) change() }
  input.oncompositionend = change
  function reset() {
    input.value = data.example.input
    change()
  }
  const title = node('div', null, 'pair')
  title.append(node('h3', t('tryLabel')), button(t('restoreSample'), () => {
    reset()
    input.focus()
    input.select()
  }, 'link'))
  const row = node('div', null, 'pair')
  row.append(node('span', t('result')), copy)
  const note = node('p', t('trialHint'), 'note')
  if (['example.json', 'studio.json-minify'].includes(item.id)) note.append(' ' + t('jsonNote'))
  demo.append(title, note, input, row, result)
  reset()
  return demo
}

async function details(item) {
  const pkg = packageFor(item, state.version)
  const value = display(item, lang)
  const summary = node('p', value.description, 'summary')
  const support = node('div', null, 'support')
  const getApp = () => link(t('app'), $('.get-app').href)
  if (!pkg) {
    if (!packageFor(item, 'current')) {
      showDialog(identity(item, true), summary, node('p', t('newOnly', item.minVersion)), actions(getApp()))
      dialog.dataset.plugin = item.id
      return
    }
    const change = button(t("showCurrent"), () => {
      state.version = 'current'
      render()
      history.replaceState(history.state, '', url())
      details(item)
    }, 'primary')
    showDialog(identity(item, true), summary, node('p', t('newOnly', item.minVersion)), actions(change, getApp()))
    dialog.dataset.plugin = item.id
    return
  }

  const old = pkg.file === item.legacy?.file
  const info = node('dl')
  pair(info, t('version'), 'Snapling ' + pkg.minVersion + (old ? '' : '+') + (old ? ' · Windows' : ' · Windows / macOS / Linux'))
  pair(info, t('author'), item.author + ' · ' + t(item.group))
  const voice = item.mode === 'voiceover'
  pair(info, t(voice ? 'sourceLicense' : 'license'), item.license)
  pair(info, 'ID', item.id + ' · v' + item.version)
  if (item.aliases.length) pair(info, t('keywords'), item.aliases.join(' · '))
  const content = node('div')
  const preview = verified(pkg)
  const primary = download(pkg, 'primary' + (old ? ' compatible' : ''), preview,
    voice ? t('getManifest') : old ? t('compatible') : item.minVersion !== '0.8.0' ? t('currentDownload') : t('download'))
  const action = actions(primary, button(t('copy'), () => copyText(url(true)), 'plain', 'copy'),
    link(t('more'), repo + '/tree/main/' + item.file.slice(0, item.file.lastIndexOf('/'))))
  const instructions = voice && node('p', t('sidecar'))
  if (voice) support.append(instructions)
  if (old) support.append(node('span', t('legacyOnly')))
  else if (item.legacy) {
    support.append(download(packageFor(item, '0.8'), 'link compatible', null, t('compatible')),
      node('span', t('compatHint')))
  } else if (item.minVersion !== '0.8.0') {
    support.append(node('span', t('newOnly', item.minVersion)), getApp())
  }
  const privacy = node('div', null, 'privacy')
  privacy.append(node('h3', t('privacy')), node('p', t('privacy-' + item.mode)))
  const id = showDialog(identity(item, true), summary, action, support, privacy, content, info)
  dialog.dataset.plugin = item.id
  content.append(node('p', t('loading'), 'note'))
  try {
    const {data, text} = await preview
    if (id !== generation || !dialog.open) return
    content.replaceChildren()
    if (item.mode === 'actions') {
      content.append(node('h3', t('how')), node('p', t('guide-' + item.id)))
      const list = node('ul', null, 'action-list')
      for (const op of data.actions) {
        const row = node('li', op.locales?.[lang] || op.name)
        const deps = new Set((op.workflow || []).filter(step => step.includes('/')).map(step => step.split('/')[0]))
        for (const dep of deps) {
          const plugin = plugins.find(p => p.id === dep && dep !== item.id)
          if (plugin) {
            const href = new URL(location.pathname, location.origin)
            href.searchParams.set('lang', lang)
            href.hash = 'id=' + plugin.id
            row.append(link(t('prerequisite') + ' · ' + display(plugin, lang).name, href.href, 'link'))
          }
        }
        list.append(row)
      }
      content.append(list)
    } else if (item.mode === 'steps') {
      content.append(sample(item, data))
    } else if (item.mode === 'prompt') {
      const key = 'sample-' + item.id
      if (item.group === 'official' && copy[key]) {
        content.append(node('h3', t('modelExample')), node('pre', t(key), 'model-example'))
      }
      content.append(node('h3', t('instruction')), node('pre', data.prompt))
    } else if (voice) {
      const platforms = node('div', null, 'components')
      for (const [target, title] of [
        ['windows-x86_64', 'Windows x64'], ['macos-aarch64', 'Mac Apple Silicon'],
        ['macos-x86_64', 'Mac Intel'], ['linux-x86_64', 'Linux x64']
      ]) {
        const name = 'studio.voiceover-' + item.version + '-' + target
        platforms.append(link(title, repo + '/releases/download/components-' + name + '/' + name + '.slc'))
      }
      instructions.after(platforms)
      content.append(node('h3', t('packs')), node('p', t('guide-voiceover')),
        link(t('voiceTerms'), repo + '/blob/main/components/voiceover/NOTICES.md'))
    } else if (sessionTools.includes(item.mode)) {
      content.append(node('h3', t('how')), node('p', t('guide-' + item.mode)))
    } else if (windows.includes(item.mode)) {
      const image = node('img', null, 'stock-preview')
      image.src = './previews/' + item.mode + '-' + lang.slice(0,2) + '.png'
      image.alt = value.name
      image.width = 1098
      image.height = 777
      const full = link('', image.src, 'stock-sample')
      full.replaceChildren(image)
      content.append(node('h3', t('how')), node('p', t('guide-' + item.mode)), full)
    } else if (item.mode === 'inventory-check') {
      const image = node('img', null, 'stock-preview')
      image.src = './previews/inventory-check' + (lang === 'zh-CN' ? '' : '-' + lang.slice(0, 2)) + '.png'
      image.alt = value.name + ' · ' + t('example')
      image.width = 1320
      image.height = 927
      const full = link('', image.src, 'stock-sample')
      full.replaceChildren(image)
      content.append(node('h3', t('example')), node('p', t('stockHelp')), full,
        link(t('stockFeedback'), repo + '/issues/new?template=inventory.yml', 'link stock-feedback'))
    } else if (item.mode === 'lan-transfer') {
      content.append(node('h3', t('how')), node('p', t('lanHelp')))
    }
    const raw = node('details')
    const contents = node('pre', pkg.file.split('/').pop() + '\nSHA-256\n' + pkg.sha256 + '\n\n' + text)
    contents.tabIndex = 0
    raw.append(node('summary', t('manifest')), contents)
    if (!old && item.legacy) raw.append(node('pre', '0.8.0 · SHA-256\n' + item.legacy.sha256))
    content.append(raw)
  } catch {
    if (id === generation && dialog.open) {
      primary.disabled = true
      content.replaceChildren(node('p', t('failed'), 'note warning'),
        button(t('retry'), () => details(item), 'plain'))
    }
  }
}

function install() {
  const list = node('ol')
  for (const key of ['intro1', 'intro2', 'intro3']) list.append(node('li', t(key)))
  const compatible = button(t('legacy'), () => {
    dialog.close()
    field.value = ''
    update({version:'0.8', query:'', mode:'all', group:'all'})
    field.focus()
  }, 'link')
  const notes = node('p', t('desktopPreview') + ' ')
  notes.append(link(t('desktopGuide'), 'https://github.com/JeffGuo7/Snapling/blob/main/docs/%E8%B7%A8%E5%B9%B3%E5%8F%B0%E6%9E%B6%E6%9E%84.md', 'link'))
  showDialog(heading(t('how')), list, notes, actions(link(t('app'), $('.get-app').href, 'primary'), compatible))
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
  for (const b of $('#versions').children) b.setAttribute('aria-pressed', String(state.version === b.dataset.version))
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
      b = button('', () => { if (mode !== state.mode) update({mode}) })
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
    const outside = state.version !== 'current' && select(plugins, {...state, version:'current'}).total > 0
    $('#empty p').textContent = t(outside ? 'onlyCurrent' : state.group === 'community' && !plugins.some(p => p.group === 'community') ? 'noCommunity' : 'noHits')
    $('#empty button').textContent = t(outside ? 'showCurrent' : 'reset')
    $('#empty button').onclick = () => {
      if (outside) {
        update({version:'current'})
        field.focus()
        return
      }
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
for (const b of $('#versions').children) b.onclick = () => {
  if (state.version !== b.dataset.version) update({version:b.dataset.version})
}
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
  if (e.target === field) {
    if (e.key === 'Enter' && selection?.rows.length) {
      e.preventDefault()
      openPlugin(selection.rows[0])
    } else if (e.key === 'ArrowDown' && selection?.rows.length) {
      e.preventDefault()
      $('.detail').focus()
    } else if (e.key === 'Escape' && field.value) {
      e.preventDefault()
      $('#clear').click()
    }
    return
  }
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
  $('#grid').setAttribute('aria-busy', 'true')
  $('#loading').hidden = false
  $('#status').textContent = t('loading')
  try {
    const data = await readFile('catalog.json', r => r.json())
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
  } finally {
    if (current === request) $('#loading').hidden = true
  }
}
restore()
document.documentElement.classList.remove('basic')
load()
