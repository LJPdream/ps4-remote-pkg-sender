'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('fs')
const os = require('os')
const path = require('path')
const http = require('http')
const express = require('express')
const { buildPkg } = require('../bench/fixtures')
const { FileRouteTable } = require('../src/shared/route-table')
const { createFileHandler } = require('../src/shared/file-handler')

function get(port, urlPath, headers = {}) {
  return new Promise((resolve, reject) => {
    const req = http.get({ host: '127.0.0.1', port, path: urlPath, headers, agent: false }, (res) => {
      const chunks = []
      res.on('data', (c) => chunks.push(c))
      res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(chunks) }))
    })
    req.on('error', reject)
  })
}

test('express catch-all handler keeps the old HTTP contract (download, Range, icon, 404)', async () => {
  const built = buildPkg(3)
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rps-http-'))
  const file = path.join(dir, 'game.pkg')
  fs.writeFileSync(file, built.buf)

  const table = new FileRouteTable()
  table.add({ patchedFilename: 'UP0001-CUSA10003_00-TEST.pkg', path: file, name: 'game.pkg' })
  table.add({ patchedFilename: 'nested/dir/other.pkg', path: file, name: 'other.pkg' })

  const app = express()
  const router = express.Router()
  router.get('/hb', (req, res) => res.json({ ok: true }))
  router.get(
    '*',
    createFileHandler(
      () => table,
      (f, req, res) => {
        res.writeHead(200, { 'Content-Type': 'image/png' })
        res.end(built.icon)
      }
    )
  )
  app.use((req, res, next) => router(req, res, next))

  const srv = await new Promise((resolve) => {
    const s = app.listen(0, '127.0.0.1', () => resolve(s))
  })
  const port = srv.address().port

  try {
    const hb = await get(port, '/hb')
    assert.equal(hb.status, 200)
    assert.deepEqual(JSON.parse(hb.body.toString()), { ok: true })

    const download = await get(port, '/UP0001-CUSA10003_00-TEST.pkg')
    assert.equal(download.status, 200)
    assert.ok(download.body.equals(built.buf))
    assert.match(download.headers['content-disposition'], /game\.pkg/)
    assert.equal(Number(download.headers['content-length']), built.buf.length)
    assert.equal(download.headers['accept-ranges'], 'bytes')

    // Range / resume must keep working (send module via res.download)
    const range = await get(port, '/UP0001-CUSA10003_00-TEST.pkg', { Range: 'bytes=0-15' })
    assert.equal(range.status, 206)
    assert.equal(range.body.length, 16)
    assert.ok(range.body.equals(built.buf.subarray(0, 16)))
    assert.equal(range.headers['content-range'], `bytes 0-15/${built.buf.length}`)

    const icon = await get(port, '/UP0001-CUSA10003_00-TEST.pkg/icon0.png')
    assert.equal(icon.status, 200)
    assert.ok(icon.body.equals(built.icon))

    // multi-segment route (dragged files / prependFullPath)
    const nested = await get(port, '/nested/dir/other.pkg')
    assert.equal(nested.status, 200)
    assert.ok(nested.body.equals(built.buf))

    const missing = await get(port, '/does-not-exist.pkg')
    assert.equal(missing.status, 404)
  } finally {
    await new Promise((r) => srv.close(r))
  }
})
