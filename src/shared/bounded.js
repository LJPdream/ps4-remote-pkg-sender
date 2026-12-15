'use strict'

/**
 * Map items through an async worker with a fixed maximum number of in-flight
 * tasks. Result order matches input order.
 */
async function mapWithConcurrency(items, limit, worker) {
  const results = new Array(items.length)
  const max = Math.max(1, Math.min(Number(limit) || 1, items.length || 1))
  let next = 0
  let failed = false

  async function run() {
    while (true) {
      if (failed) return
      const i = next++
      if (i >= items.length) return
      try {
        results[i] = await worker(items[i], i)
      } catch (e) {
        failed = true
        throw e
      }
    }
  }

  await Promise.all(Array.from({ length: max }, run))
  return results
}

module.exports = { mapWithConcurrency }
