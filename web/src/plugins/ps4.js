import { api } from '@/api'
import { useAppStore } from '@/store'

const ps4 = {
  type: {
    game: 6,
    ac: 7,
    patch: 8,
    license: 9,
  },

  getTimeout(min = 2000) {
    const timeout = useAppStore().getPS4Timeout
    return timeout < min ? min : timeout
  },

  getErrorCodeMessage(code = '') {
    let message = code
    if (code == 2157510681) message = code + " | task doesn't exist (?)"
    if (code == 2157510663) message = code + ' | already installed (?)'
    if (code == 2157510677) message = code + ' | It seems to be installed already'
    if (code == 2157510789) message = code + ' | Not enough storage'
    return message
  },

  async checkServer() {
    const data = await api.checkHeartbeat()
    return { data }
  },

  async checkPS4() {
    const data = await api.ps4Check()
    return { data, status: 200, statusText: 'OK' }
  },

  async isInstalled(file) {
    const data = await api.ps4IsInstalled(file.cusa)
    const exists = data?.exists === 'true' || data?.exists === true
    const message = exists
      ? file.name + ' exists already on your PS4'
      : file.name + ' can be installed.'
    const type = exists ? 'warning' : 'success'
    const size = exists ? data?.size || '' : ''
    return {
      data: {
        message,
        type,
        exists,
        size,
      },
    }
  },
}

export default ps4
