export const DEFAULT_LOG_LIMIT = 200
export const DEFAULT_PS4_LOG_LIMIT = 500
export const DEFAULT_SERVER_LOG_LIMIT = 500

export function pushCapped(list, item, limit = DEFAULT_LOG_LIMIT) {
  list.unshift(item)
  if (limit > 0 && list.length > limit) list.length = limit
  return list
}
