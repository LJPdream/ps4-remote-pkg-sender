import { api } from '@/api'
import { compareVersions } from '@/utils/format'

const git = {
  repo: 'https://api.github.com/repos/gkiokan/ps4-remote-pkg-sender/releases/latest',

  async getLatestRelease() {
    const release = await api.checkLatestRelease()
    if (!release) return null
    return {
      ...release,
      tag_name: release.tag || '',
      html_url: release.htmlUrl || release.html_url || '',
      assets: (release.assets || []).map((asset) => ({
        ...asset,
        browser_download_url: asset.url || asset.browser_download_url || '',
      })),
    }
  },

  getVersion(item) {
    if (!item) return null
    if (item.tag_name) return item.tag_name.replace('v', '')
    return null
  },

  compareVersion(v1, v2) {
    return compareVersions(v1, v2)
  },
}

export default git
