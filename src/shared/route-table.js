'use strict'

const ICON_SUFFIX = '/icon0.png'

/**
 * Normalize a URL path the way the old express routes matched it: express is
 * case-insensitive by default and (without strict routing) ignores a single
 * trailing slash. The catch-all Map lookup must keep those semantics.
 */
function normalizePath(pathname) {
  let key = String(pathname == null ? '' : pathname)
  if (key.charAt(0) === '/') key = key.slice(1)
  if (key.endsWith('/')) key = key.slice(0, -1)
  return key.toLowerCase()
}

/**
 * Lookup table from URL path (without leading slash) to the served file.
 * Every file registers its download path and its icon path, preserving the
 * exact URL contract of the old per-file express routes:
 *   /<patchedFilename>             -> download
 *   /<patchedFilename>/icon0.png   -> icon
 *
 * Duplicate keys keep the first registered file (same as the old behaviour,
 * where the first matching express route won).
 */
class FileRouteTable {
  constructor() {
    this.map = new Map()
    this.routes = []
  }

  add(file) {
    const base = String(file.patchedFilename)
    const baseKey = normalizePath(base)
    if (!this.map.has(baseKey)) {
      this.map.set(baseKey, { file, icon: false })
      this.routes.push('/' + base)
    }
    const iconKey = normalizePath(base + ICON_SUFFIX)
    if (!this.map.has(iconKey)) {
      this.map.set(iconKey, { file, icon: true })
      this.routes.push('/' + base + ICON_SUFFIX)
    }
    return this
  }

  resolve(pathname) {
    return this.map.get(normalizePath(pathname)) || null
  }

  /** Route list for the Server window UI, in registration order. */
  list(extraRoutes = []) {
    return extraRoutes.concat(this.routes)
  }

  clear() {
    this.map.clear()
    this.routes.length = 0
  }

  get size() {
    return this.map.size
  }
}

module.exports = { FileRouteTable, ICON_SUFFIX, normalizePath }
