'use strict'

/**
 * Build an express-compatible handler backed by a FileRouteTable.
 * getTable: FileRouteTable or () => FileRouteTable (rebuilt on file-list changes)
 * sendIcon: (file, req, res) => void
 */
function createFileHandler(getTable, sendIcon) {
  return function fileHandler(req, res, next) {
    const table = typeof getTable === 'function' ? getTable() : getTable
    if (!table) return next()
    const entry = table.resolve(req.path)
    if (!entry) return next()
    if (entry.icon) return sendIcon(entry.file, req, res)
    return res.download(entry.file.path, entry.file.name)
  }
}

module.exports = { createFileHandler }
