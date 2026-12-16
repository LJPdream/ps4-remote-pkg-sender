import { api } from '@/api'

const ps4_goldhen = {
  async checkPS4() {
    return api.goldhenCheck()
  },

  async install(file) {
    if (!file.url) {
      throw new Error("Can't find file URL for " + file.name)
    }
    const sfo = file.sfo || {}
    return api.goldhenInstall({
      id: sfo.CONTENT_ID || '',
      contentUrl: file.url,
      iconPath: file.image || '',
      contentName: sfo.TITLE || '',
    })
  },
}

export default ps4_goldhen
