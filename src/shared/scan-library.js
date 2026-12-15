'use strict'

// Directory scanning + PKG item creation, extracted from plugins/fs.js so it
// can be unit-tested and benchmarked without Electron/Vuex.
//
// Changes vs. the old implementation:
//  - async readdir instead of readdirSync on the renderer UI thread
//  - bounded concurrency for SFO parsing instead of unbounded Promise.all
//  - one file descriptor per PKG (src/shared/pkg-info.js) instead of streams
//  - SFO results cached by path + mtime + size (readSFOHeader can be toggled
//    without re-parsing the whole library)

const fsp = require('fs').promises
const path = require('path')
const { readPkgInfo } = require('./pkg-info')
const { mapWithConcurrency } = require('./bounded')

const FORBIDDEN = new Set([
  '$RECYCLE.BIN',
  'desktop.ini',
  '.Spotlight',
  '.Spotlight-V100',
  '.Trashes',
  '.Trash',
  'Thumbs.db',
  '.DS_Store',
])

const SFO_KEYS = [
  'APP_TYPE',
  'APP_VER',
  'ATTRIBUTE',
  'ATTRIBUTE2',
  'CATEGORY',
  'CONTENT_ID',
  'PUBTOOLINFO',
  'PUBTOOLMINVER',
  'PUBTOOLVER',
  'SYSTEM_VER',
  'TITLE',
  'TITLE_ID',
  'VERSION',
]

const SFO_CONCURRENCY = 8
const SFO_CACHE_MAX = 5000
const sfoCache = new Map()

async function getFiles(folder, deep = false) {
  const files = []
  let entries
  try {
    entries = await fsp.readdir(folder, { withFileTypes: true })
  } catch (e) {
    console.log('Error reading folder', folder)
    console.log(e)
    return files
  }

  for (const entry of entries) {
    if (FORBIDDEN.has(entry.name)) continue
    const fullPath = path.join(folder, entry.name)
    if (entry.isDirectory() && deep) {
      files.push(...(await getFiles(fullPath, deep)))
    } else {
      files.push(fullPath)
    }
  }
  console.log('Found ' + files.length + ' Files')
  return files
}

function isFile(item) {
  return !!path.extname(item)
}

function isPKG(item) {
  return path.extname(item).includes('pkg')
}

function formatBytes(bytes = null, decimals = 2, k = 1000) {
  if (!bytes) return 'n/a'
  if (bytes === 0) return '0 Bytes'

  const dm = decimals < 0 ? 0 : decimals
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB', 'PB', 'EB', 'ZB', 'YB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i]
}

/**
 * Cached SFO read. Cache key includes mtime + size so replaced files re-parse.
 * Pass `stats` only from stat() (follows symlinks): an lstat() result for a
 * symlink never changes when the target file is replaced.
 * Returns { readSFOHeader: true, ...SFO_KEYS }.
 */
async function readSfoCached(filePath, stats) {
  const st = stats || (await fsp.stat(filePath))
  const cacheKey = `${filePath}|${st.mtimeMs}|${st.size}`
  const hit = sfoCache.get(cacheKey)
  if (hit) {
    // refresh recency
    sfoCache.delete(cacheKey)
    sfoCache.set(cacheKey, hit)
    return hit
  }

  const sfo = { readSFOHeader: true }
  const info = await readPkgInfo(filePath, { generateParamSfo: true, generateIcon0: false })
  if (info && info.paramSfo) {
    SFO_KEYS.forEach((key) => {
      sfo[key] = info.paramSfo[key]
    })
  }
  sfoCache.set(cacheKey, sfo)
  while (sfoCache.size > SFO_CACHE_MAX) sfoCache.delete(sfoCache.keys().next().value)
  return sfo
}

function clearSfoCache() {
  sfoCache.clear()
}

/**
 * options: { readSFOHeader = false, shouldPrefix = false }
 * Mirrors the old plugins/fs.js createItem() item shape.
 */
async function createItem(item, folder = '', options = {}) {
  const { readSFOHeader = false, shouldPrefix = false } = options
  const isFileItem = isFile(item)
  if (!isFileItem) return false

  const fileName = path.basename(item)
  const fullPath = path.resolve(folder, item)
  let patchedFilename
  if (shouldPrefix) {
    patchedFilename =
      fullPath.charAt(0) == '/'
        ? fullPath.substr(1).replace(/[^a-zA-Z0-9-_./]/g, '')
        : fullPath.replace(/[^a-zA-Z0-9-_./]/g, '')
  } else {
    patchedFilename = fileName.replace(/[^a-zA-Z0-9-_.]/g, '')
  }

  const stats = await fsp.stat(fullPath)
  const size = formatBytes(stats.size, 2)
  const searchCUSA = fileName.match(/(CUSA\d{5})/i)
  let cusa = searchCUSA ? searchCUSA[0].toUpperCase() : ''

  let sfo = { readSFOHeader }
  if (readSFOHeader) {
    try {
      sfo = await readSfoCached(fullPath, stats)
      cusa = sfo.TITLE_ID
    } catch (e) {
      console.error('Error in PKG Extraction: ' + e)
    }
  }

  return {
    name: fileName,
    status: 'n/a',
    percentage: 0,
    rest: 0,
    task: '',
    ext: path.extname(item),
    path: fullPath,
    url: null,
    type: 'local',
    cusa,
    isFile: isFileItem,
    patchedFilename,
    sizeInBytes: stats.size,
    size,
    logs: [],
    sfo,
    image: null,
  }
}

/**
 * Scan `folder` for *.pkg files and build queue-ready items.
 * options: { scanSubdir = false, readSFOHeader = false, shouldPrefix = false }
 */
async function scanPkgDirectory(folder = '', options = {}) {
  if (!folder) {
    console.log('::fs | No base_path given for the server.')
    return []
  }
  const { scanSubdir = false, readSFOHeader = false, shouldPrefix = false } = options

  const allFiles = await getFiles(folder, scanSubdir)
  const pkgFiles = allFiles.filter((file) => isPKG(file))
  const items = await mapWithConcurrency(pkgFiles, SFO_CONCURRENCY, (file) =>
    createItem(file, folder, { readSFOHeader, shouldPrefix })
  )
  console.log('Found files ' + items.length)
  return items.filter(Boolean)
}

module.exports = {
  getFiles,
  isFile,
  isPKG,
  formatBytes,
  createItem,
  readSfoCached,
  clearSfoCache,
  scanPkgDirectory,
  SFO_KEYS,
  SFO_CONCURRENCY,
}
