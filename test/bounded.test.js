'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const { mapWithConcurrency } = require('../src/shared/bounded')
const { pushCapped, DEFAULT_LOG_LIMIT } = require('../src/shared/log-ring')
const { ByteLruCache } = require('../src/shared/icon-cache')

test('mapWithConcurrency respects the limit and keeps result order', async () => {
  let inFlight = 0
  let peak = 0
  const items = Array.from({ length: 25 }, (_, i) => i)
  const results = await mapWithConcurrency(items, 4, async (item) => {
    inFlight++
    peak = Math.max(peak, inFlight)
    await new Promise((r) => setTimeout(r, 2 + (item % 3)))
    inFlight--
    return item * 2
  })
  assert.equal(peak, 4)
  assert.deepEqual(results, items.map((i) => i * 2))
})

test('mapWithConcurrency handles empty input and limits larger than input', async () => {
  assert.deepEqual(await mapWithConcurrency([], 8, async (x) => x), [])
  assert.deepEqual(await mapWithConcurrency([1, 2], 8, async (x) => x + 1), [2, 3])
})

test('mapWithConcurrency stops taking new items after a worker rejects', async () => {
  const started = []
  await assert.rejects(
    mapWithConcurrency([0, 1, 2, 3, 4, 5], 2, async (i) => {
      started.push(i)
      if (i === 0) throw new Error('boom')
      await new Promise((r) => setTimeout(r, 10))
      return i
    }),
    /boom/
  )
  assert.deepEqual(started.sort(), [0, 1])
})

test('pushCapped keeps the newest entries and caps the list length', () => {
  const logs = []
  for (let i = 0; i < 10; i++) pushCapped(logs, { i }, 3)
  assert.equal(logs.length, 3)
  assert.deepEqual(logs.map((x) => x.i), [9, 8, 7])

  const defaults = []
  for (let i = 0; i < DEFAULT_LOG_LIMIT + 50; i++) pushCapped(defaults, i)
  assert.equal(defaults.length, DEFAULT_LOG_LIMIT)
  assert.equal(defaults[0], DEFAULT_LOG_LIMIT + 49)
})

test('ByteLruCache evicts by entry count and by bytes, refreshing recency on get', () => {
  const cache = new ByteLruCache({ maxEntries: 2, maxBytes: 100 })
  const a = Buffer.alloc(10)
  const b = Buffer.alloc(10)
  const c = Buffer.alloc(10)
  cache.set('a', a)
  cache.set('b', b)
  assert.equal(cache.get('a'), a) // a becomes most recent
  cache.set('c', c) // evicts b
  assert.equal(cache.get('b'), undefined)
  assert.equal(cache.get('a'), a)
  assert.equal(cache.get('c'), c)

  const big = new ByteLruCache({ maxEntries: 10, maxBytes: 25 })
  big.set('x', Buffer.alloc(20))
  big.set('y', Buffer.alloc(20)) // evicts x
  assert.equal(big.get('x'), undefined)
  assert.equal(big.get('y').length, 20)

  big.set('huge', Buffer.alloc(100)) // larger than maxBytes: not cached
  assert.equal(big.get('huge'), undefined)
})
