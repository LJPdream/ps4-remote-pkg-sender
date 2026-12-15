'use strict'

/*
 * Performance benchmark suite (no test framework, pure Node >= 22).
 *
 *   node --expose-gc bench/run.js [--label my-run] [--only scan,routes,http,icon,poll]
 *
 * Each run measures the old mechanisms (baseline) next to the Phase 1
 * implementations in src/shared (optimized) in the same pass. --label only
 * names the output file bench/results/<label>.json.
 */

const fs = require('fs')
const fsp = fs.promises
const path = require('path')
const http = require('http')
const { performance, monitorEventLoopDelay } = require('perf_hooks')
const { ensureFixtures } = require('./fixtures')

const ROOT = path.join(__dirname, '..')
const RESULTS_DIR = path.join(__dirname, 'results')

function parseArgs(argv) {
  const out = {}
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (a.startsWith('--')) {
      const [k, v] = a.slice(2).split('=')
      if (v !== undefined) out[k] = v
      else if (argv[i + 1] && !argv[i + 1].startsWith('--')) out[k] = argv[++i]
      else out[k] = true
    }
  }
  return out
}

const args = parseArgs(process.argv.slice(2))
const label = args.label || 'latest'
const only = args.only ? String(args.only).split(',') : null
const want = (name) => !only || only.includes(name)

function shared(name) {
  // Fail loudly: swallowing a syntax/require error here would silently run only
  // the baseline rows and still exit 0.
  return require(path.join(ROOT, 'src/shared', name))
}

function round(n, digits = 1) {
  if (!Number.isFinite(n)) return n
  const p = Math.pow(10, digits)
  return Math.round(n * p) / p
}

async function measure(fn) {
  if (global.gc) global.gc()
  const before = process.memoryUsage().heapUsed
  const hist = monitorEventLoopDelay({ resolution: 10 })
  hist.enable()
  const t0 = performance.now()
  const value = await fn()
  const ms = performance.now() - t0
  hist.disable()
  if (global.gc) global.gc()
  const after = process.memoryUsage().heapUsed
  return {
    ms: round(ms, 1),
    loopP99Ms: round(hist.percentile(99) / 1e6, 1),
    loopMaxMs: round(hist.max / 1e6, 1),
    heapDeltaKB: round((after - before) / 1024, 0),
    value,
  }
}

/* ------------------------------------------------------------------ scan */

function readdirSyncDeep(folder, deep) {
  const files = []
  try {
    const entries = fs.readdirSync(folder, { withFileTypes: true })
    for (const entry of entries) {
      const fullPath = path.join(folder, entry.name)
      if (entry.isDirectory() && deep) files.push(...readdirSyncDeep(fullPath, deep))
      else files.push(fullPath)
    }
  } catch (e) {
    console.error('readdir error', e.message)
  }
  return files
}

async function benchScan(fixtures) {
  const { getPs4PkgInfo } = require('@njzy/ps4-pkg-info')
  const scanLib = shared('scan-library')
  const rows = []

  for (const n of [10, 100, 1000]) {
    const dir = fixtures.scanDirs[n]

    // baseline: sync recursive readdir + unbounded Promise.all of stream-based SFO reads
    const base = await measure(async () => {
      const files = readdirSyncDeep(dir, false).filter((f) => path.extname(f).includes('pkg'))
      const out = await Promise.all(files.map((item) => getPs4PkgInfo(item, { generateBase64Icon: false })))
      return out.length
    })
    rows.push(scanRow(n, 'baseline', base))

    if (scanLib) {
      const opt = await measure(async () => {
        const files = await scanLib.scanPkgDirectory(dir, { scanSubdir: false, readSFOHeader: true, shouldPrefix: false })
        return files.length
      })
      rows.push(scanRow(n, 'optimized', opt))
    }
  }
  return rows
}

// heapDeltaKB is not comparable across the baseline/optimized pair in the same
// process (the pre-optimized GC reclaims baseline garbage), so it is omitted.
function scanRow(n, mode, m) {
  return { n, mode, files: m.value, ms: m.ms, loopP99Ms: m.loopP99Ms, loopMaxMs: m.loopMaxMs }
}

/* ---------------------------------------------------------------- routes */

function httpGet(agent, port, urlPath) {
  return new Promise((resolve, reject) => {
    const req = http.get({ host: '127.0.0.1', port, path: urlPath, agent }, (res) => {
      res.resume()
      res.on('end', () => resolve(res.statusCode))
    })
    req.on('error', reject)
  })
}

function listen(app) {
  return new Promise((resolve) => {
    const srv = app.listen(0, '127.0.0.1', () => resolve(srv))
  })
}

function buildOldRouteApp(files) {
  const express = require('express')
  const app = express()
  const router = express.Router()
  for (const file of files) {
    router.get('/' + file.patchedFilename, (req, res) => res.end('ok'))
    router.get('/' + file.patchedFilename + '/icon0.png', (req, res) => res.end('ok'))
  }
  app.use((req, res, next) => router(req, res, next))
  return app
}

function buildNewRouteApp(files) {
  const express = require('express')
  const routeTable = shared('route-table')
  if (!routeTable) return null
  const table = new routeTable.FileRouteTable()
  for (const file of files) table.add(file)
  const app = express()
  const router = express.Router()
  router.get('*', (req, res, next) => {
    const entry = table.resolve(req.path)
    if (!entry) return next()
    res.end('ok')
  })
  app.use((req, res, next) => router(req, res, next))
  return app
}

async function benchRoutes(fixtures) {
  const rows = []
  const requests = 1500

  for (const n of [100, 1000]) {
    const files = fs
      .readdirSync(fixtures.scanDirs[n])
      .filter((f) => f.endsWith('.pkg'))
      .map((name) => ({ patchedFilename: name, name }))
    const target = '/' + files[files.length - 1].patchedFilename // worst case for linear route matching

    for (const mode of ['baseline', 'optimized']) {
      const app = mode === 'baseline' ? buildOldRouteApp(files) : buildNewRouteApp(files)
      if (!app) continue
      const srv = await listen(app)
      const port = srv.address().port
      const agent = new http.Agent({ keepAlive: true, maxSockets: 1 })
      for (let i = 0; i < 50; i++) await httpGet(agent, port, target)
      const lat = []
      const t0 = performance.now()
      for (let i = 0; i < requests; i++) {
        const s = performance.now()
        const status = await httpGet(agent, port, target)
        lat.push(performance.now() - s)
        if (status !== 200) throw new Error('unexpected status ' + status)
      }
      const elapsed = (performance.now() - t0) / 1000
      lat.sort((a, b) => a - b)
      rows.push({
        n,
        mode,
        requests,
        rps: round(requests / elapsed, 0),
        p50Ms: round(lat[Math.floor(lat.length * 0.5)], 2),
        p99Ms: round(lat[Math.floor(lat.length * 0.99)], 2),
      })
      agent.destroy()
      await new Promise((r) => srv.close(r))
    }
  }
  return rows
}

/* ------------------------------------------------------------------ http */

function downloadRange(port, rangeHeader, filePath = '/file') {
  return new Promise((resolve, reject) => {
    const t0 = performance.now()
    const headers = {}
    if (rangeHeader) headers.Range = rangeHeader
    const req = http.get({ host: '127.0.0.1', port, path: filePath, headers, agent: false }, (res) => {
      let bytes = 0
      let ttfbMs = null
      res.on('data', (chunk) => {
        if (ttfbMs === null) ttfbMs = performance.now() - t0
        bytes += chunk.length
      })
      res.on('end', () => {
        resolve({ status: res.statusCode, headers: res.headers, bytes, ttfbMs: round(ttfbMs, 2), ms: round(performance.now() - t0, 1) })
      })
    })
    req.on('error', reject)
  })
}

async function benchHttp(fixtures) {
  const express = require('express')
  const app = express()
  app.get('/file', (req, res) => res.download(fixtures.large, 'large.pkg'))
  const srv = await listen(app)
  const port = srv.address().port
  const sizeMB = fixtures.largeSize / 1024 / 1024

  // Range / resume support check (must behave identically after refactor)
  const probe = await downloadRange(port, 'bytes=1048576-1114111')
  const rangeOk =
    probe.status === 206 &&
    probe.bytes === 65536 &&
    String(probe.headers['content-range'] || '').startsWith('bytes 1048576-1114111/')

  // single stream: first 64 MB
  const chunkMB = 64
  let cpu0 = process.cpuUsage()
  let t0 = performance.now()
  const single = await downloadRange(port, `bytes=0-${chunkMB * 1024 * 1024 - 1}`)
  let elapsed = (performance.now() - t0) / 1000
  let cpu = process.cpuUsage(cpu0)
  const singleOut = {
    mbps: round(chunkMB / elapsed, 1),
    ttfbMs: single.ttfbMs,
    cpuPct: round((cpu.user + cpu.system) / 1e6 / elapsed * 100, 1),
  }

  // 4 concurrent streams: 32 MB each
  const eachMB = 32
  cpu0 = process.cpuUsage()
  t0 = performance.now()
  const parallel = await Promise.all(
    [0, 1, 2, 3].map((i) =>
      downloadRange(port, `bytes=${i * eachMB * 1024 * 1024}-${(i + 1) * eachMB * 1024 * 1024 - 1}`)
    )
  )
  elapsed = (performance.now() - t0) / 1000
  cpu = process.cpuUsage(cpu0)
  const parallelOut = {
    mbps: round((eachMB * 4) / elapsed, 1),
    ttfbMs: round(Math.min(...parallel.map((p) => p.ttfbMs)), 2),
    cpuPct: round((cpu.user + cpu.system) / 1e6 / elapsed * 100, 1),
  }

  await new Promise((r) => srv.close(r))
  return {
    fileMB: sizeMB,
    rangeResume: { ok: rangeOk, status: probe.status, bytes: probe.bytes, contentRange: probe.headers['content-range'] },
    single: singleOut,
    concurrent4: parallelOut,
  }
}

/* ------------------------------------------------------------------ icon */

async function benchIcon(fixtures) {
  const { getPs4PkgInfo } = require('@njzy/ps4-pkg-info')
  const pkgInfo = shared('pkg-info')
  const cacheLib = shared('icon-cache')
  const rows = []
  const iterations = 20

  const baseTimes = []
  for (let i = 0; i < iterations; i++) {
    const s = performance.now()
    await getPs4PkgInfo(fixtures.single, { generateBase64Icon: true })
    baseTimes.push(performance.now() - s)
  }
  rows.push({ mode: 'baseline', firstMs: round(baseTimes[0], 2), repeatAvgMs: round(avg(baseTimes.slice(1)), 2) })

  if (pkgInfo && cacheLib) {
    const cache = new cacheLib.ByteLruCache()
    const times = []
    for (let i = 0; i < iterations; i++) {
      const s = performance.now()
      const st = await fsp.stat(fixtures.single)
      const key = `${fixtures.single}|${st.mtimeMs}|${st.size}`
      let icon = cache.get(key)
      if (!icon) {
        const info = await pkgInfo.readPkgInfo(fixtures.single, { generateParamSfo: false, generateIcon0: true })
        icon = info.icon0Raw
        cache.set(key, icon)
      }
      times.push(performance.now() - s)
    }
    rows.push({ mode: 'optimized', firstMs: round(times[0], 2), repeatAvgMs: round(avg(times.slice(1)), 2) })
  }
  return rows
}

function avg(arr) {
  return arr.reduce((a, b) => a + b, 0) / (arr.length || 1)
}

/* ------------------------------------------------------------------ poll */

function makePollPayload(i) {
  return {
    status: 'success',
    bits: 394,
    error: 0,
    length: 2667446272,
    transferred: i * 1600000,
    length_total: 2667446272,
    transferred_total: i * 1600000,
    num_index: 1,
    num_total: 1,
    rest_sec: 1116,
    rest_sec_total: 1116,
    preparing_percent: 100,
    local_copy_percent: 0,
    task: '268435806',
    title: 'Synthetic Test Game',
  }
}

async function benchPoll() {
  const logRing = shared('log-ring')
  const polls = 1638 // one hour at the default 2200 ms interval
  const rows = []

  let oldLogs
  const old = await measure(async () => {
    oldLogs = []
    for (let i = 0; i < polls; i++) oldLogs.unshift(makePollPayload(i))
    return oldLogs.length
  })
  rows.push({ mode: 'baseline', polls, entriesKept: oldLogs.length, heapDeltaKB: old.heapDeltaKB })

  if (logRing) {
    let newLogs
    const opt = await measure(async () => {
      newLogs = []
      for (let i = 0; i < polls; i++) logRing.pushCapped(newLogs, Object.freeze(makePollPayload(i)), logRing.DEFAULT_LOG_LIMIT)
      return newLogs.length
    })
    rows.push({ mode: 'optimized', polls, entriesKept: newLogs.length, heapDeltaKB: opt.heapDeltaKB })
  }
  return rows
}

/* ------------------------------------------------------------------- main */

async function main() {
  fs.mkdirSync(RESULTS_DIR, { recursive: true })
  const fixtures = ensureFixtures()
  const result = {
    label,
    generatedAt: new Date().toISOString(),
    node: process.version,
    platform: process.platform + '-' + process.arch,
  }

  if (want('scan')) {
    result.scan = await benchScan(fixtures)
    console.log('\n== scan (SFO/header parse, ms) ==')
    console.table(result.scan)
  }
  if (want('routes')) {
    result.routes = await benchRoutes(fixtures)
    console.log('\n== routes (express lookup, worst-case path) ==')
    console.table(result.routes)
  }
  if (want('http')) {
    result.http = await benchHttp(fixtures)
    console.log('\n== http (res.download of 256 MB sparse pkg) ==')
    console.dir(result.http, { depth: null })
  }
  if (want('icon')) {
    result.icon = await benchIcon(fixtures)
    console.log('\n== icon0.png parse (ms/op) ==')
    console.table(result.icon)
  }
  if (want('poll')) {
    result.poll = await benchPoll()
    console.log('\n== poll logs after 1638 polls (1 h @ 2.2 s) ==')
    console.table(result.poll)
  }

  const outFile = path.join(RESULTS_DIR, `${label}.json`)
  fs.writeFileSync(outFile, JSON.stringify(result, null, 2))
  console.log('\nSaved ' + outFile)
}

main().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
