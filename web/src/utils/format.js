export function formatBytes(bytes, decimals = 2, k = 1000) {
  if (!bytes) return 'n/a'
  if (bytes === 0) return '0 Bytes'
  const dm = decimals < 0 ? 0 : decimals
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB', 'PB', 'EB', 'ZB', 'YB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i]
}

export function compareVersions(v1, v2) {
  const v1Parts = String(v1 || '').split('.')
  const v2Parts = String(v2 || '').split('.')
  const length = Math.max(v1Parts.length, v2Parts.length)
  for (let i = 0; i < length; i++) {
    const value = (parseInt(v1Parts[i]) || 0) - (parseInt(v2Parts[i]) || 0)
    if (value < 0) return -1
    if (value > 0) return 1
  }
  return 0
}

export function secondsToString(seconds) {
  if (!seconds) return ''
  seconds = Number(seconds)
  const d = Math.floor(seconds / (3600 * 24))
  const h = Math.floor((seconds % (3600 * 24)) / 3600)
  const m = Math.floor((seconds % 3600) / 60)
  const s = Math.floor(seconds % 60)
  const dDisplay = d > 0 ? d + 'd ' : ''
  const hDisplay = h > 0 ? h + 'h ' : ''
  const mDisplay = m > 0 ? m + 'm ' : ''
  const sDisplay = s > 0 ? s + 's ' : ''
  return dDisplay + hDisplay + mDisplay + sDisplay
}

export function stringifyToHex(obj) {
  return JSON.stringify(obj, (key, value) => {
    if (typeof value === 'number') {
      return '0x' + value.toString(16)
    }
    return value
  })
}

export function basename(p) {
  if (!p) return 'n/a'
  const clean = String(p).replace(/[\\/]+$/, '')
  const idx = Math.max(clean.lastIndexOf('/'), clean.lastIndexOf('\\'))
  return idx >= 0 ? clean.slice(idx + 1) : clean
}

export function extname(p) {
  if (!p) return ''
  const base = basename(p)
  const idx = base.lastIndexOf('.')
  if (idx <= 0) return ''
  return base.slice(idx)
}

export function isFile(item) {
  return !!extname(item)
}

export function isPKG(item) {
  return extname(item).includes('pkg')
}
