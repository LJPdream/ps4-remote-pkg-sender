'use strict'

// Synthetic but format-valid PS4 PKG fixtures for benchmarks/tests.
// Layout: 0x20 header | 32-byte table entries | param.sfo | icon0.png | (sparse padding)

const fs = require('fs')
const path = require('path')

const FIXTURE_ROOT = path.join(__dirname, '.fixtures')

function align4(n) {
  return (n + 3) & ~3
}

/**
 * Build a minimal valid param.sfo buffer.
 * entries: [{ key, type: 'string' | 'int', value }]
 */
function buildSfo(entries) {
  const headerSize = 20
  const sectionSize = 16
  const labelStart = headerSize + entries.length * sectionSize

  let labelCursor = 0
  const labelLayout = entries.map((entry) => {
    const bytes = Buffer.from(entry.key + '\0', 'utf8')
    const layout = { offset: labelCursor, bytes }
    labelCursor += bytes.length
    return layout
  })

  const labelPtr = labelStart
  const rawDataPtr = labelPtr + labelCursor
  const dataPtr = align4(rawDataPtr)

  let dataCursor = 0
  const dataLayout = entries.map((entry) => {
    let bytes
    let used
    let type
    if (entry.type === 'int') {
      bytes = Buffer.alloc(4)
      bytes.writeUInt32LE(entry.value, 0)
      used = 4
      type = 4
    } else {
      bytes = Buffer.from(String(entry.value) + '\0', 'utf8')
      used = bytes.length
      type = 2
    }
    const layout = { offset: dataCursor, bytes, used, type }
    dataCursor += bytes.length
    return layout
  })

  const total = dataPtr + dataCursor
  const buf = Buffer.alloc(total)
  buf.writeUInt32LE(0x46535000, 0) // magic "\0PSF"
  buf.writeUInt32LE(0x00000101, 4)
  buf.writeUInt32LE(labelPtr, 8)
  buf.writeUInt32LE(dataPtr, 12)
  buf.writeUInt32LE(entries.length, 16)

  entries.forEach((entry, i) => {
    const off = headerSize + i * sectionSize
    const label = labelLayout[i]
    const data = dataLayout[i]
    label.bytes.copy(buf, labelPtr + label.offset)
    data.bytes.copy(buf, dataPtr + data.offset)
    buf.writeUInt16LE(label.offset, off)
    buf.writeUInt8(data.type, off + 3)
    buf.writeUInt32LE(data.used, off + 4)
    buf.writeUInt32LE(data.bytes.length, off + 8)
    buf.writeUInt32LE(data.offset, off + 12)
  })

  return buf
}

function defaultSfoEntries(seed = 0) {
  return [
    { key: 'APP_TYPE', type: 'int', value: 1 },
    { key: 'APP_VER', type: 'string', value: '01.00' },
    { key: 'CATEGORY', type: 'string', value: 'gd' },
    { key: 'CONTENT_ID', type: 'string', value: `UP0001-CUSA${String(10000 + (seed % 90000)).padStart(5, '0')}_00-TESTGAME${String(seed % 1000).padStart(4, '0')}` },
    { key: 'SYSTEM_VER', type: 'int', value: 0x05050000 },
    { key: 'TITLE', type: 'string', value: `Synthetic Test Game ${seed}` },
    { key: 'TITLE_ID', type: 'string', value: `CUSA${String(10000 + (seed % 90000)).padStart(5, '0')}` },
    { key: 'VERSION', type: 'string', value: '01.00' },
  ]
}

function buildIcon(seed = 0) {
  // Minimal PNG signature + IHDR-ish header + deterministic payload; parser only needs bytes.
  const buf = Buffer.alloc(2048 + (seed % 7) * 128)
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]).copy(buf, 0)
  for (let i = 8; i < buf.length; i++) buf[i] = (i * 31 + seed) & 0xff
  return buf
}

/**
 * Build a valid PKG buffer (header + table + param.sfo + icon0).
 */
function buildPkg(seed = 0) {
  const sfo = buildSfo(defaultSfoEntries(seed))
  const icon = buildIcon(seed)
  const tableOffset = 0x20
  const entrySize = 32
  const entries = [
    { id: 0x1000, offset: 0, size: sfo.length, buf: sfo },
    { id: 0x1200, offset: 0, size: icon.length, buf: icon },
  ]
  let cursor = tableOffset + entries.length * entrySize
  for (const entry of entries) {
    entry.offset = cursor
    cursor = align4(cursor + entry.size)
  }
  const total = cursor
  const buf = Buffer.alloc(total)
  buf.write('\x7fCNT', 0, 'binary')
  buf.writeUInt32BE(entries.length, 0x10)
  buf.writeUInt32BE(tableOffset, 0x18)
  entries.forEach((entry, i) => {
    const off = tableOffset + i * entrySize
    buf.writeUInt32BE(entry.id, off)
    buf.writeUInt32BE(0, off + 4)
    buf.writeUInt32BE(0, off + 8)
    buf.writeUInt32BE(0, off + 12)
    buf.writeUInt32BE(entry.offset, off + 16)
    buf.writeUInt32BE(entry.size, off + 20)
    entry.buf.copy(buf, entry.offset)
  })
  return { buf, sfo, icon }
}

function writePkg(filePath, seed = 0, minSize = 0) {
  const { buf } = buildPkg(seed)
  fs.mkdirSync(path.dirname(filePath), { recursive: true })
  fs.writeFileSync(filePath, buf)
  if (minSize > buf.length) fs.truncateSync(filePath, minSize) // sparse padding
  return filePath
}

function dirHasCount(dir, count) {
  try {
    return fs.readdirSync(dir).filter((f) => f.endsWith('.pkg')).length === count
  } catch (_) {
    return false
  }
}

/**
 * Create all fixtures once. Returns paths.
 */
function ensureFixtures() {
  fs.mkdirSync(FIXTURE_ROOT, { recursive: true })

  const scanDirs = {}
  for (const n of [10, 100, 1000]) {
    const dir = path.join(FIXTURE_ROOT, `scan-${n}`)
    if (!dirHasCount(dir, n)) {
      fs.rmSync(dir, { recursive: true, force: true })
      fs.mkdirSync(dir, { recursive: true })
      for (let i = 0; i < n; i++) {
        const name = `UP0001-CUSA${String(10000 + i).padStart(5, '0')}_00-TEST${String(i).padStart(4, '0')}.pkg`
        fs.writeFileSync(path.join(dir, name), buildPkg(i).buf)
      }
    }
    scanDirs[n] = dir
  }

  const single = path.join(FIXTURE_ROOT, 'single.pkg')
  if (!fs.existsSync(single)) writePkg(single, 42)

  const large = path.join(FIXTURE_ROOT, 'large-256m.pkg')
  const largeSize = 256 * 1024 * 1024
  if (!fs.existsSync(large) || fs.statSync(large).size !== largeSize) {
    writePkg(large, 7, largeSize)
  }

  return { root: FIXTURE_ROOT, scanDirs, single, large, largeSize }
}

module.exports = { FIXTURE_ROOT, buildPkg, buildSfo, buildIcon, writePkg, ensureFixtures, defaultSfoEntries }
