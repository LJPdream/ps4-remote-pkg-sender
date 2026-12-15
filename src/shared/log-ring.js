'use strict'

const DEFAULT_LOG_LIMIT = 200
const DEFAULT_PS4_LOG_LIMIT = 500
const DEFAULT_SERVER_LOG_LIMIT = 500

/**
 * Prepend an item to a log array and keep at most `limit` entries.
 * Works on plain arrays and on Vue 2 reactive arrays.
 */
function pushCapped(list, item, limit = DEFAULT_LOG_LIMIT) {
  list.unshift(item)
  if (limit > 0 && list.length > limit) list.length = limit
  return list
}

module.exports = {
  pushCapped,
  DEFAULT_LOG_LIMIT,
  DEFAULT_PS4_LOG_LIMIT,
  DEFAULT_SERVER_LOG_LIMIT,
}
