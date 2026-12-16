import { api } from '@/api'

const ps5 = {
  async checkPS5() {
    return api.ps5Check()
  },

  async install(file) {
    if (!file.url) {
      throw new Error("Can't find file URL for " + file.name)
    }
    return api.ps5Install(file.url)
  },
}

export default ps5
