'use strict'

// Minimal PKG header / param.sfo reader.
// Replaces the stream-per-range approach of @njzy/ps4-pkg-info with one file
// descriptor per file and exact-range reads. Pure Node, no Electron imports.

const fsp = require('fs').promises

const PKG_MAGIC = '\x7fCNT'
const HEADER_SIZE = 0x20
const TABLE_TOTAL_POS = 0x10
const TABLE_OFFSET_POS = 0x18
const TABLE_ENTRY_SIZE = 32
const ID_PARAM_SFO = 0x1000
const ID_ICON0 = 0x1200
const MAX_TABLE_ENTRIES = 100000
const MAX_SFO_SIZE = 1024 * 1024
const MAX_ICON_SIZE = 8 * 1024 * 1024

async function readExact(handle, position, length) {
  const buf = Buffer.allocUnsafe(length)
  let read = 0
  while (read < length) {
    const res = await handle.read(buf, read, length - read, position + read)
    if (res.bytesRead === 0) throw new Error('Unexpected end of PKG file')
    read += res.bytesRead
  }
  return buf
}

async function readPkgTable(handle) {
  // Read the header once (short files are allowed to fail on the magic check,
  // matching the old "Invalid file format" error for non-PKG data).
  const magic = Buffer.alloc(4)
  const magicRead = await handle.read(magic, 0, 4, 0)
  if (magicRead.bytesRead < 4 || magic.toString('latin1') !== PKG_MAGIC) {
    throw new Error('Invalid file format')
  }
  // handle.read may return a short read; use readExact for the rest of the header.
  const base = Buffer.concat([magic, await readExact(handle, 4, HEADER_SIZE - 4)])

  const total = base.readUInt32BE(TABLE_TOTAL_POS)
  const tableOffset = base.readUInt32BE(TABLE_OFFSET_POS)
  if (total > MAX_TABLE_ENTRIES) throw new Error('PKG file table too large: ' + total)

  const table = await readExact(handle, tableOffset, total * TABLE_ENTRY_SIZE)
  const entries = {}
  for (let i = 0; i < total; i++) {
    const off = i * TABLE_ENTRY_SIZE
    const id = table.readUInt32BE(off)
    if (id !== ID_PARAM_SFO && id !== ID_ICON0) continue
    const offset = table.readUInt32BE(off + 16)
    const size = table.readUInt32BE(off + 20)
    if (id === ID_PARAM_SFO) entries.paramSfo = { offset, size }
    else entries.icon0 = { offset, size }
    if (entries.paramSfo && entries.icon0) break
  }
  if (!entries.paramSfo && !entries.icon0) throw new Error('customTableEntryStruct is not found')
  return entries
}

/**
 * Parse a param.sfo buffer into a plain { KEY: value } object.
 * Mirrors the behaviour of @njzy/ps4-pkg-info's parser (string + integer sections).
 */
function parseSfo(buf) {
  if (buf.length < 20) throw new Error('Invalid SFO header')
  const labelPtr = buf.readUInt32LE(8)
  const dataPtr = buf.readUInt32LE(12)
  const sectionTotal = buf.readUInt32LE(16)
  const data = {}

  for (let i = 0; i < sectionTotal; i++) {
    const off = 20 + i * 16
    if (off + 16 > buf.length) break
    const labelOffset = buf.readUInt16LE(off)
    const dataType = buf.readUInt8(off + 3)
    const usedDataField = buf.readUInt32LE(off + 4)
    const dataOffset = buf.readUInt32LE(off + 12)

    const labelStart = labelPtr + labelOffset
    if (labelStart >= buf.length) continue
    let labelEnd = buf.indexOf(0, labelStart)
    if (labelEnd < 0) labelEnd = buf.length
    const label = buf.toString('utf8', labelStart, labelEnd)

    let value = ''
    const start = dataPtr + dataOffset
    if (dataType === 2) {
      const end = Math.min(buf.length, start + Math.max(usedDataField - 1, 0))
      value = start <= end ? buf.toString('utf8', start, end) : ''
    } else if (dataType === 4) {
      if (start + 4 <= buf.length) value = buf.readUInt32LE(start)
    }
    data[label] = value
  }
  return data
}

/**
 * Read PKG metadata. One open() + exact-range reads.
 * options: { generateParamSfo = true, generateIcon0 = true }
 * returns { paramSfo?, icon0Raw? }
 */
async function readPkgInfo(filePath, options = {}) {
  const { generateParamSfo = true, generateIcon0 = true } = options
  if (!generateParamSfo && !generateIcon0) return {}

  const handle = await fsp.open(filePath, 'r')
  try {
    const table = await readPkgTable(handle)
    const out = {}
    if (generateParamSfo && table.paramSfo) {
      const { offset, size } = table.paramSfo
      if (size > MAX_SFO_SIZE) throw new Error('param.sfo too large: ' + size)
      const sfoBuf = await readExact(handle, offset, size)
      out.paramSfo = parseSfo(sfoBuf)
    }
    if (generateIcon0 && table.icon0) {
      const { offset, size } = table.icon0
      if (size > MAX_ICON_SIZE) throw new Error('icon0.png too large: ' + size)
      out.icon0Raw = await readExact(handle, offset, size)
    }
    return out
  } finally {
    await handle.close()
  }
}

module.exports = {
  readPkgInfo,
  parseSfo,
  readPkgTable,
  PKG_MAGIC,
  ID_PARAM_SFO,
  ID_ICON0,
  MAX_SFO_SIZE,
  MAX_ICON_SIZE,
}
