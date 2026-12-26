import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { display, filename, draft, index, select, verify } from '../site/model.mjs'
import { tags, copy } from '../site/strings.mjs'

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
    assert.equal(draft(filename(item.id), bytes).id, item.id)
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
