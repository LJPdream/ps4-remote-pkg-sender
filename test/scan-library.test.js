'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('fs')
const os = require('os')
const path = require('path')
const { buildPkg } = require('../bench/fixtures')
const scan = require('../src/shared/scan-library')

function makeLibrary() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rps-scan-'))
  fs.writeFileSync(path.join(dir, 'UP0001-CUSA11111_00-ALPHA0000000.pkg'), buildPkg(1).buf)
  fs.writeFileSync(path.join(dir, 'UP0001-CUSA22222_00-BRAVO0000000.pkg'), buildPkg(2).buf)
  fs.writeFileSync(path.join(dir, 'notes.txt'), 'not a pkg')
  fs.mkdirSync(path.join(dir, 'sub'))
  fs.writeFileSync(path.join(dir, 'sub', 'CUSA33333.pkg'), buildPkg(3).buf)
  return dir
}

test('scanPkgDirectory returns the old item shape and parses SFO', async () => {
  const dir = makeLibrary()
  const items = await scan.scanPkgDirectory(dir, { readSFOHeader: true, shouldPrefix: false })

  assert.equal(items.length, 2)
  const item = items.find((i) => i.name.includes('CUSA11111'))
  assert.ok(item)
  assert.equal(item.type, 'local')
  assert.equal(item.status, 'n/a')
  assert.equal(item.ext, '.pkg')
  assert.equal(item.path, path.join(dir, item.name))
  assert.equal(item.patchedFilename, item.name)
  assert.equal(item.cusa, 'CUSA10001') // TITLE_ID from the parsed SFO
  assert.equal(item.sfo.TITLE, 'Synthetic Test Game 1')
  assert.equal(item.sfo.readSFOHeader, true)
  assert.ok(item.sizeInBytes > 0)
  assert.ok(Array.isArray(item.logs))
  assert.equal(item.url, null)
})

test('scanSubdir controls recursion', async () => {
  const dir = makeLibrary()
  const flat = await scan.scanPkgDirectory(dir, { scanSubdir: false })
  const deep = await scan.scanPkgDirectory(dir, { scanSubdir: true })
  assert.equal(flat.length, 2)
  assert.equal(deep.length, 3)
  assert.ok(deep.some((i) => i.name === 'CUSA33333.pkg'))
})

test('without readSFOHeader CUSA comes from the filename and sfo is not parsed', async () => {
  const dir = makeLibrary()
  const items = await scan.scanPkgDirectory(dir, { readSFOHeader: false })
  const item = items.find((i) => i.name.includes('CUSA22222'))
  assert.equal(item.cusa, 'CUSA22222')
  assert.equal(item.sfo.readSFOHeader, false)
})

test('invalid PKG bytes are tolerated and only the filename CUSA is used', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rps-badpkg-'))
  fs.writeFileSync(path.join(dir, 'CUSA99999.pkg'), 'not a pkg file')

  // readSFOHeader off must not need the bytes to be a valid PKG
  const plain = await scan.scanPkgDirectory(dir, { readSFOHeader: false })
  assert.equal(plain.length, 1)
  assert.equal(plain[0].cusa, 'CUSA99999')
  assert.equal(plain[0].sfo.readSFOHeader, false)

  // readSFOHeader on logs the parse error but keeps the item usable
  const withSfo = await scan.scanPkgDirectory(dir, { readSFOHeader: true })
  assert.equal(withSfo.length, 1)
  assert.equal(withSfo[0].cusa, 'CUSA99999')
  assert.equal(withSfo[0].sfo.readSFOHeader, true)
})

test('symlinked PKG SFO cache is keyed by the target, not the link', async () => {
  const dir = makeLibrary()
  const target = path.join(dir, 'UP0001-CUSA11111_00-ALPHA0000000.pkg')
  const link = path.join(dir, 'CUSA44444-link.pkg')
  try {
    fs.symlinkSync(target, link)
  } catch (e) {
    return // symlink creation may need privileges on Windows
  }

  const first = await scan.createItem(link, '', { readSFOHeader: true })
  assert.equal(first.cusa, 'CUSA10001')
  assert.equal(first.sizeInBytes, fs.statSync(target).size)

  fs.writeFileSync(target, buildPkg(7).buf)
  const future = new Date(Date.now() + 5000)
  fs.utimesSync(target, future, future)

  const second = await scan.createItem(link, '', { readSFOHeader: true })
  assert.notEqual(second.sfo, first.sfo)
  assert.equal(second.sfo.TITLE, 'Synthetic Test Game 7')
  assert.equal(second.cusa, 'CUSA10007')
})

test('shouldPrefix uses the sanitized full path as patchedFilename', async () => {
  const dir = makeLibrary()
  const items = await scan.scanPkgDirectory(dir, { shouldPrefix: true })
  const item = items[0]
  assert.ok(!item.patchedFilename.startsWith('/'))
  assert.ok(item.patchedFilename.endsWith(item.name))
  assert.ok(item.patchedFilename.includes(path.basename(dir)))
})

test('SFO results are cached by path+mtime+size and invalidated when the file changes', async () => {
  const dir = makeLibrary()
  const file = path.join(dir, 'UP0001-CUSA11111_00-ALPHA0000000.pkg')
  scan.clearSfoCache()

  const first = await scan.readSfoCached(file)
  const second = await scan.readSfoCached(file)
  assert.equal(first, second) // same cached object

  const replacement = buildPkg(7).buf
  fs.writeFileSync(file, replacement)
  const future = new Date(Date.now() + 5000)
  fs.utimesSync(file, future, future)
  const third = await scan.readSfoCached(file)
  assert.notEqual(third, first)
  assert.equal(third.TITLE, 'Synthetic Test Game 7')
})

test('scanPkgDirectory returns [] for an empty path and tolerates unreadable folders', async () => {
  assert.deepEqual(await scan.scanPkgDirectory(''), [])
  assert.deepEqual(await scan.scanPkgDirectory(path.join(os.tmpdir(), 'rps-does-not-exist-' + Date.now())), [])
})
