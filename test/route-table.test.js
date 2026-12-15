'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const { FileRouteTable } = require('../src/shared/route-table')
const { createFileHandler } = require('../src/shared/file-handler')

const files = [
  { patchedFilename: 'UP0001-CUSA10000_00-TEST.pkg', path: '/pkg/a.pkg', name: 'a.pkg' },
  { patchedFilename: 'dragged/b.pkg', path: '/pkg/b.pkg', name: 'b.pkg' },
]

test('URL contract: download and icon paths resolve to the right file', () => {
  const table = new FileRouteTable()
  files.forEach((f) => table.add(f))

  const download = table.resolve('/UP0001-CUSA10000_00-TEST.pkg')
  assert.equal(download.file.path, '/pkg/a.pkg')
  assert.equal(download.icon, false)

  const icon = table.resolve('/UP0001-CUSA10000_00-TEST.pkg/icon0.png')
  assert.equal(icon.file.path, '/pkg/a.pkg')
  assert.equal(icon.icon, true)

  // multi-segment paths (dragged files, prependFullPath)
  assert.equal(table.resolve('/dragged/b.pkg').file.path, '/pkg/b.pkg')
  assert.equal(table.resolve('/dragged/b.pkg/icon0.png').icon, true)

  // resolve also accepts paths without the leading slash
  assert.equal(table.resolve('dragged/b.pkg').file.path, '/pkg/b.pkg')

  // unknown paths must fall through to express (404), like before
  assert.equal(table.resolve('/missing.pkg'), null)
  assert.equal(table.resolve('/dragged/b.pkg/other.png'), null)
  assert.equal(table.resolve('/dragged'), null)
})

test('URL matching stays case-insensitive and accepts a single trailing slash like express', () => {
  const table = new FileRouteTable()
  files.forEach((f) => table.add(f))

  // express default routing matched /FOO.PKG and /foo.pkg/ for a /foo.pkg route
  assert.equal(table.resolve('/UP0001-CUSA10000_00-TEST.PKG').file.path, '/pkg/a.pkg')
  assert.equal(table.resolve('/UP0001-CUSA10000_00-TEST.pkg/').file.path, '/pkg/a.pkg')
  assert.equal(table.resolve('/Dragged/B.pkg/ICON0.PNG').icon, true)
  assert.equal(table.resolve('/dragged/b.pkg/icon0.png/').file.path, '/pkg/b.pkg')

  // express non-strict routing accepted only one trailing slash
  assert.equal(table.resolve('/dragged/b.pkg//'), null)
})

test('duplicate keys keep the first registered file (old express route order)', () => {
  const table = new FileRouteTable()
  const first = { patchedFilename: 'same.pkg', path: '/first.pkg', name: 'first.pkg' }
  const second = { patchedFilename: 'same.pkg', path: '/second.pkg', name: 'second.pkg' }
  table.add(first)
  table.add(second)
  assert.equal(table.resolve('/same.pkg').file.path, '/first.pkg')
  assert.equal(table.resolve('/same.pkg/icon0.png').file.path, '/first.pkg')

  // express routes were case-insensitive, so a case variant is a duplicate too
  table.add({ patchedFilename: 'SAME.PKG', path: '/third.pkg', name: 'third.pkg' })
  assert.equal(table.resolve('/SAME.PKG').file.path, '/first.pkg')
  assert.deepEqual(table.list(), ['/same.pkg', '/same.pkg/icon0.png'])
})

test('list() preserves registration order and includes heartbeat first', () => {
  const table = new FileRouteTable()
  files.forEach((f) => table.add(f))
  assert.deepEqual(table.list(['/hb']), [
    '/hb',
    '/UP0001-CUSA10000_00-TEST.pkg',
    '/UP0001-CUSA10000_00-TEST.pkg/icon0.png',
    '/dragged/b.pkg',
    '/dragged/b.pkg/icon0.png',
  ])
})

test('createFileHandler dispatches download, icon and next()', () => {
  let table = new FileRouteTable()
  files.forEach((f) => table.add(f))
  const icons = []
  const handler = createFileHandler(() => table, (file) => icons.push(file))

  let downloaded = null
  const res = {
    download(p, n) {
      downloaded = { p, n }
    },
  }
  let nextCalls = 0
  const next = () => {
    nextCalls++
  }

  handler({ path: '/UP0001-CUSA10000_00-TEST.pkg' }, res, next)
  assert.deepEqual(downloaded, { p: '/pkg/a.pkg', n: 'a.pkg' })

  handler({ path: '/UP0001-CUSA10000_00-TEST.pkg/icon0.png' }, res, next)
  assert.equal(icons.length, 1)
  assert.equal(icons[0].path, '/pkg/a.pkg')

  handler({ path: '/nope.pkg' }, res, next)
  assert.equal(nextCalls, 1)

  // handler resolves the table lazily, so replacing it on file-list changes works
  const replacement = new FileRouteTable()
  replacement.add({ patchedFilename: 'new.pkg', path: '/pkg/new.pkg', name: 'new.pkg' })
  table = replacement
  handler({ path: '/new.pkg' }, res, next)
  assert.deepEqual(downloaded, { p: '/pkg/new.pkg', n: 'new.pkg' })
  handler({ path: '/UP0001-CUSA10000_00-TEST.pkg' }, res, next)
  assert.equal(nextCalls, 2)
})
