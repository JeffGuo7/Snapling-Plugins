import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { display, filename, draft, index, select, verify, packageFor } from '../site/model.mjs'
import { exampleFor } from '../site/examples.mjs'
import { tags, copy, release } from '../site/strings.mjs'

const file = name => readFile(new URL('../' + name, import.meta.url))
const catalog = JSON.parse(await file('catalog.json'))
const items = index(catalog.plugins)
const local = items.find(p => p.id === 'example.slug')
const lan = items.find(p => p.id === 'studio.lan-transfer')

test('four complete translations with matching placeholders', async () => {
  for (const [key, values] of Object.entries(copy)) {
    assert.equal(values.length, tags.length, key)
    for (const value of values) {
      assert.ok(value.trim(), key)
      assert.deepEqual(value.match(/\{\d+\}/g), values[0].match(/\{\d+\}/g), key)
    }
  }
  const html = String(await file('index.html'))
  assert.ok(html.includes('data-version="current" data-t="current" aria-pressed="true">' + copy.current[0] + '</button>'))
  for (const label of copy.current) assert.ok(label.includes(release))
  for (const page of ['README.md', 'README.en.md', 'README.ja.md', 'README.ko.md']) {
    const link = String(await file(page)).split('\n').find(line => line.includes('/#start)'))
    assert.ok(link?.includes(release), page)
  }
  for (const [, key] of html.matchAll(/data-t="([^"]+)"/g)) assert.ok(copy[key], key)
  assert.equal(display(local, 'ja-JP').name, 'スラッグ作成')
  assert.equal(display(local, 'zh-CN').name, local.name)
})

test('catalog search across UI languages, permissions, author and page boundaries', () => {
  assert.equal(select(items, {query: 'LAN 파일'}).rows[0].id, lan.id)
  assert.equal(select(items, {query: '  ＳＬＵＧ '}).rows[0].id, local.id)
  assert.equal(select(items, {mode: 'steps', query: 'lan-transfer'}).total, 0)
  assert.equal(select(items, {group: 'community'}).total, items.filter(p => p.group === 'community').length)
  for (let i = 0; i < 157; i++) {
    const data = Array.from({length:i}, () => local)
    const {current, pages} = select(data, {page: Number.MAX_SAFE_INTEGER})
    assert.equal(current, pages)
    const seen = Array.from({length:pages}, (_, k) => select(data, {page:k + 1}).rows.length)
    assert.equal(seen.reduce((a, b) => a+b, 0), i)
  }
  assert.equal(select(items, {page:NaN}).current, 1)
})

test('only verified catalog files are offered to the browser', async () => {
  for (const item of items) {
    const bytes = await file(item.file)
    const verified = await verify(item, bytes)
    assert.equal(verified.data.id, item.id)
    if (item.mode === 'voiceover') {
      assert.throws(() => draft(filename(item.id), bytes), /Invalid draft/)
      assert.equal(packageFor(item,'0.14.0'),null)
      assert.equal(packageFor(item,'0.15.0'),item)
      assert.throws(() => index([{...item, group:'community'}]))
    } else if (item.mode === 'actions') {
      assert.equal(verified.data.schema, 2)
      assert.equal(packageFor(item, '0.18.0'), null)
      assert.equal(packageFor(item, '0.19.0'), item)
      assert.throws(() => draft(filename(item.id), bytes), /Invalid draft/)
      assert.throws(() => index([{...item, minVersion:'0.15.0'}]))
    } else assert.equal(draft(filename(item.id), bytes).id, item.id)
    const altered = Buffer.from(bytes)
    altered[0] ^= 1
    await assert.rejects(verify(item, altered), /Hash mismatch/)
  }
  for (const id of ['../file', 'a.b/c', 'a:b', 'https://a.b', 'a.b.', 'a..b']) assert.equal(filename(id), '')
  for (const patch of [{group:'all'}, {mode:'script'}, {file:'https://example.org/'}, {icon:'../x'}, {bytes:-1}]) {
    assert.throws(() => index([{...local, ...patch}]))
  }
  assert.throws(() => index([{...local, legacy: {...local.legacy, file: '../x'}}]))
  assert.throws(() => index([{...lan, legacy: local.legacy}]))
  assert.throws(() => index([local, local]))
})

test('draft does not execute markup or strip duplicate keys', async () => {
  const bytes = await file(local.file)
  const source = String(bytes).replace('"schema":', '"schema": 1, "schema":')
  const value = draft('a.snapling', Buffer.from(source))
  assert.equal(value.text.split('"schema"').length, 3)
  assert.throws(() => draft('a.exe', bytes))
  assert.throws(() => draft('a.snapling', Buffer.alloc(32769)))
  assert.throws(() => draft('a.snapling', Buffer.from(JSON.stringify({...JSON.parse(bytes), command: 'run'}))))
})

test('version selector uses real 0.8 descriptors and skips unsupported downloads', async () => {
  const native = {...local, group:'community', minVersion:'0.8.0', legacy:undefined}
  const opts = {version:'0.8'}
  const legacy = items.filter(item => item.legacy)
  assert.equal(select(items, opts).total, legacy.length + items.filter(i => i.minVersion === '0.8.0').length)
  assert.equal(select(items, {...opts, mode:'lan-transfer'}).total, 0)
  assert.equal(select([native], opts).total, 1)
  assert.equal(packageFor(native, '0.8'), native)
  assert.equal(packageFor(lan, '0.8'), null)
  assert.throws(() => index([{...lan, minVersion:'0.8.0'}]))
  for (const item of legacy) {
    const original = packageFor(item, 'current')
    const old = packageFor(item, '0.8')
    assert.equal(original, item)
    assert.equal(original.minVersion, '0.9.0')
    assert.equal(old.minVersion, '0.8.0')
    assert.equal(old.file, item.legacy.file)
    const data = await file(old.file)
    assert.equal((await verify(old, data)).data.id, item.id)
    await assert.rejects(verify(item, data))
    await assert.rejects(verify(old, await file(item.file)))
  }
})

test('local demos match the published files and decline untrusted definitions', async () => {
  const run = {}
  for (const item of items) {
    const {example} = JSON.parse(await file(item.file))
    if (item.mode !== 'steps' || item.group !== 'official') {
      assert.equal(exampleFor(item, example), null)
      continue
    }
    const demo = exampleFor(item, example)
    // Additional plugins may ship a static example before a browser demo.
    if (!demo) continue
    run[item.id] = demo
    assert.equal(demo(example.input).result, example.output)
    assert.equal(exampleFor({...item, group:'community'}, example), null)
    assert.equal(exampleFor(item, {...example, output:'!wrong'}), null)
  }
  assert.ok(Object.keys(run).length >= 12)
  const split = run['studio.list-lines']
  assert.equal(split(' 甲， New  York、乙;丙；丁| 戊｜甲,, ').result, '甲\nNew York\n乙\n丙\n丁\n戊\n甲\n\n')
  assert.equal(split('A , , B').result, 'A\n\nB')
  assert.equal(split('a\u200bb').error, 'plainText')
  assert.equal(run['studio.filename']('  a\\/b:*?"<>|.txt  ').result, 'a＼／b：＊？＂＜＞｜.txt')
  assert.equal(run['studio.halfwidth-numbers']('Ａ００１２３４５６７８９＋－，．％／円').result, 'Ａ00123456789+-,.%/円')
  assert.equal(run['studio.html-escape']('<a>"&amp;\'').result, '&lt;a&gt;&quot;&amp;amp;&#39;')
  assert.equal(run['studio.html-escape']('"'.repeat(3000)).error, 'limit')
  assert.equal(run['studio.character-count']('🙋‍♀️').error, 'plainText')
  assert.equal(run['studio.character-count']('a😄字').result, '3')
  assert.equal(run['studio.character-count']('x'.repeat(4097)).error, 'plainText')
  assert.equal(run['studio.json-minify']('{"2":1, "10": 0}').result, '{"10":0,"2":1}')
  assert.equal(run['example.json']('{"a":9007199254740993}').error, 'invalidJson')
  assert.equal(run['studio.url-encode']("1! *+").result, '1%21%20%2A%2B')
  assert.equal(run['studio.url-decode']('+%41').result, '+A')
  assert.equal(run['studio.url-decode']('%C3').error, 'invalidUrl')
  assert.equal(run['studio.url-decode']('%00').error, 'limit')
  assert.equal(run['example.slug']('  Summit   Lake ' ).result, 'summit-lake')
  assert.equal(run['shopdesk.new-product-title']('  New\t hat').result, '【新品】 NEW HAT')
})

test('five native panels require 0.11, show local previews and reject parameters', async () => {
  for (const name of ['pdf-tools','batch-images','batch-rename','qr-code','text-diff']) {
    const item = items.find(x => x.id === 'studio.' + name)
    assert.equal(item.mode, name)
    assert.equal(item.minVersion,'0.11.0')
    assert.equal(packageFor(item,'0.11'),item)
    for (const v of ['0.8','0.9','0.10']) assert.equal(packageFor(item,v), null)
    assert.ok(select(items, {mode:'steps',query:item.id}).total)
    assert.throws(() => index([{...item,minVersion:'0.10.0'}]))
    const data = JSON.parse(await file(item.file))
    assert.throws(() => draft(filename(item.id),Buffer.from(JSON.stringify({...data, path:'test'}))))
    assert.ok(copy['privacy-' + name] && copy['guide-' + name])
    for (const tag of tags) assert.ok((await file('previews/' + name + '-' + tag.slice(0,2) + '.png')).length)
  }
  assert.ok(packageFor(items.find(p=>p.id==='shopdesk.inventory-check'),'0.10'))
})

test('inventory stays on supported hosts and can be found in four languages', async () => {
  const stock = items.find(i => i.id === 'shopdesk.inventory-check')
  assert.equal(stock.minVersion, '0.10.0')
  assert.equal(stock.host, 'windows-0.10.0+')
  assert.throws(() => index([{...stock, minVersion:'0.9.0'}]))
  assert.throws(() => index([{...stock, legacy:local.legacy}]))
  for (const version of ['0.8','0.9']) {
    assert.equal(packageFor(stock, version), null)
    assert.equal(select(items, {mode:'inventory-check', version}).total, 0)
  }
  assert.equal(packageFor(lan, '0.9'), lan)
  for (const tag of tags) {
    assert.equal(select(items, {query:display(stock, tag).name}).rows[0].id, stock.id)
  }
  const data = await file(stock.file)
  assert.equal(draft(filename(stock.id), data).id, stock.id)
  assert.throws(() => draft(filename(stock.id), Buffer.from(
    JSON.stringify({...JSON.parse(data),path:'prices.csv'}))))
})

test('0.14 tools are offered on current and excluded from older downloads', async () => {
  for (const name of ['file-search','recent-shots','clip-shelf']) {
    const item = items.find(row => row.mode === name)
    assert.equal(item.minVersion, '0.14.0')
    for (const level of ['0.8','0.9','0.10','0.11','0.12','0.13']) assert.equal(packageFor(item, level), null)
    assert.equal(packageFor(item, '0.14'), item)
    assert.equal(packageFor(item, 'current'), item)
    const {data} = await verify(item, await file(item.file))
    assert.equal(data.icon, name)
    assert.equal(copy['guide-'+name].length,4)
    assert.equal(copy['privacy-'+name].length,4)
    assert.throws(() => draft('x.snapling',Buffer.from(JSON.stringify({...data,path:'/tmp'}))))
  }
})

test('voiceover is a native component for 0.15+ with separate model terms', () => {
  const voice = items.find(p => p.id === 'studio.voiceover')
  assert.equal(voice.mode, 'voiceover')
  assert.equal(voice.minVersion, '0.15.0')
  assert.equal(select(items, {version:'0.14',query:voice.id}).total, 0)
  assert.equal(select(items, {version:'current',query:'tts'}).rows[0].id, voice.id)
  assert.throws(() => index([{...voice, version:'../custom'}]))
  assert.throws(() => index([{...voice, minVersion:'0.14.0'}]))
  for (const line of copy['privacy-voiceover']) assert.match(line,/CC BY-NC/)
})
