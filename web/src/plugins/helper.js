import { formatBytes, secondsToString, stringifyToHex } from '@/utils/format'

const helper = {
  getServerStatusType(i = '') {
    if (i === 'error') return 'danger'
    if (i === 'running') return 'success'
    return ''
  },

  getAppStoreType(type = '') {
    if (type === 'game' || type === 'hb game') return 'success'
    if (type === 'media') return 'primary'
    if (type === 'utility') return 'warning'
    if (type === 'emulator') return 'danger'
    return ''
  },

    getFileStatus(type = '') {
        if (type === 'error' || type === 'exists') return 'danger'
        if (type === 'serving' || type === 'pause') return 'info'
    if (type === 'finish' || type === 'installed') return 'success'
    if (type === 'installing') return 'primary'
    if (type === 'in queue') return 'warning'
    return ''
  },

  getFileSizeType(size = '') {
    if (String(size).includes('Bytes')) return 'info'
    if (String(size).includes('MB')) return 'success'
    if (String(size).includes('GB')) return 'primary'
    return ''
  },

  stringifyToHex,
  parse(o) {
    try {
      return JSON.parse(o)
    } catch (e) {
      return o
    }
  },
  secondsToString,
  formatBytes,

  is(val, a = true, b = false, fb = false) {
    if (val) return a
    if (!val) return b
    return fb
  },

  prettyPrint(input = {}) {
    const jsonLine = /^( *)("[\w]+": )?("[^"]*"|[\w.+-]*)?([,[{])?$/gm
    const replacer = function (match, pIndent, pKey, pVal, pEnd) {
      const key = '<span class="json-key" style="color: brown">'
      const val = '<span class="json-value" style="color: gray">'
      const str = '<span class="json-string" style="color: olive">'
      let r = pIndent || ''
      if (pKey) r = r + key + pKey.replace(/[: ]/g, '') + '</span>: '
      if (pVal) r = r + (pVal[0] === '"' ? str : val) + pVal + '</span>'
      return r + (pEnd || '')
    }
    return JSON.stringify(input, null, 3)
      .replace(/&/g, '&amp;')
      .replace(/\\"/g, '&quot;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(jsonLine, replacer)
  },
}

export default helper
