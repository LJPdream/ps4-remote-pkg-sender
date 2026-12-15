'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('fs')
const os = require('os')
const path = require('path')
const { buildPkg, buildSfo } = require('../bench/fixtures')
const { readPkgInfo, parseSfo } = require('../src/shared/pkg-info')
const { getPs4PkgInfo } = require('@njzy/ps4-pkg-info')

function tempFile(name, buf) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rps-test-'))
  const file = path.join(dir, name)
  fs.writeFileSync(file, buf)
  return file
}

test('parseSfo reads string and integer sections', () => {
  const sfo = parseSfo(
    buildSfo([
      { key: 'TITLE', type: 'string', value: 'Hello' },
      { key: 'APP_TYPE', type: 'int', value: 1 },
      { key: 'SYSTEM_VER', type: 'int', value: 0x05050000 },
    ])
  )
  assert.equal(sfo.TITLE, 'Hello')
  assert.equal(sfo.APP_TYPE, 1)
  assert.equal(sfo.SYSTEM_VER, 0x05050000)
})

test('readPkgInfo returns the same SFO and icon as @njzy/ps4-pkg-info', async () => {
  const built = buildPkg(123)
  const file = tempFile('sample.pkg', built.buf)

  const ours = await readPkgInfo(file, { generateParamSfo: true, generateIcon0: true })
  const theirs = await getPs4PkgInfo(file, { generateBase64Icon: false })

  // NOTE: the fixture puts icon0 at EOF, where the old library's inclusive
  // createReadStream end hides its off-by-one; see the trailing-data test below.
  assert.deepEqual(ours.paramSfo, theirs.paramSfo)
  assert.ok(Buffer.isBuffer(ours.icon0Raw))
  assert.ok(ours.icon0Raw.equals(theirs.icon0Raw))
  assert.ok(ours.icon0Raw.equals(built.icon))
  assert.equal(ours.paramSfo.TITLE, 'Synthetic Test Game 123')
  assert.match(ours.paramSfo.TITLE_ID, /^CUSA\d{5}$/)
})

test('readPkgInfo reads exactly the icon size when data follows the icon', async () => {
  const built = buildPkg(123)
  const file = tempFile('trailing.pkg', Buffer.concat([built.buf, Buffer.alloc(16, 0xaa)]))

  const ours = await readPkgInfo(file, { generateParamSfo: false, generateIcon0: true })

  // The old library used createReadStream({ end: offset + size }) (inclusive)
  // and returned one extra byte when the icon was not at EOF. Reading exactly
  // `size` bytes is the intentional fix.
  assert.ok(ours.icon0Raw.equals(built.icon))
  assert.equal(ours.icon0Raw.length, built.icon.length)
})

test('readPkgInfo can read only the SFO or only the icon', async () => {
  const file = tempFile('sample.pkg', buildPkg(5).buf)
  const sfoOnly = await readPkgInfo(file, { generateParamSfo: true, generateIcon0: false })
  assert.ok(sfoOnly.paramSfo)
  assert.equal(sfoOnly.icon0Raw, undefined)

  const iconOnly = await readPkgInfo(file, { generateParamSfo: false, generateIcon0: true })
  assert.equal(iconOnly.paramSfo, undefined)
  assert.ok(Buffer.isBuffer(iconOnly.icon0Raw))
})

test('readPkgInfo rejects non-PKG data', async () => {
  const file = tempFile('bad.pkg', Buffer.from('not a pkg file at all'))
  await assert.rejects(() => readPkgInfo(file), /Invalid file format/)
})

test('readPkgInfo rejects truncated files', async () => {
  const built = buildPkg(9)
  const file = tempFile('truncated.pkg', built.buf.subarray(0, 40))
  await assert.rejects(() => readPkgInfo(file))
})

test('readPkgInfo does not leak open descriptors', async () => {
  const file = tempFile('sample.pkg', buildPkg(1).buf)
  const before = await fs.promises.readdir('/dev/fd').catch(() => null)
  if (!before) return // /dev/fd is not available on Windows
  for (let i = 0; i < 50; i++) await readPkgInfo(file)
  const after = await fs.promises.readdir('/dev/fd')
  assert.ok(after.length <= before.length + 2, `leaked descriptors: ${after.length - before.length}`)
})
