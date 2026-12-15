'use strict'

/**
 * Small byte-bounded LRU cache used for parsed icon0.png buffers.
 */
class ByteLruCache {
  constructor({ maxEntries = 200, maxBytes = 32 * 1024 * 1024 } = {}) {
    this.maxEntries = maxEntries
    this.maxBytes = maxBytes
    this.map = new Map()
    this.bytes = 0
  }

  get(key) {
    const value = this.map.get(key)
    if (value === undefined) return undefined
    // refresh recency
    this.map.delete(key)
    this.map.set(key, value)
    return value
  }

  set(key, value) {
    const size = value && value.length ? value.length : 0
    if (this.map.has(key)) {
      const old = this.map.get(key)
      this.bytes -= old && old.length ? old.length : 0
      this.map.delete(key)
    }
    if (size > this.maxBytes) return
    this.map.set(key, value)
    this.bytes += size
    while (this.map.size > this.maxEntries || this.bytes > this.maxBytes) {
      const oldestKey = this.map.keys().next().value
      const oldest = this.map.get(oldestKey)
      this.map.delete(oldestKey)
      this.bytes -= oldest && oldest.length ? oldest.length : 0
    }
  }

  clear() {
    this.map.clear()
    this.bytes = 0
  }

  get size() {
    return this.map.size
  }
}

module.exports = { ByteLruCache }
