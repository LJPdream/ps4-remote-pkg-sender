import { api } from '@/api'
import { useAppStore } from '@/store'
import { basename, extname, formatBytes, isFile, isPKG } from '@/utils/format'

const fs = {
  async getFilesFromBasePath(folder = '', scanSubdir = false) {
    if (!folder) return []
    const app = useAppStore()
    return api.scanLibrary({
      basePath: folder,
      scanSubdir,
      readSfo: app.getReadSFOHeader,
      shouldPrefix: app.getPrefixFullPath,
    })
  },

  getFileName(p = null) {
    if (!p) return 'n/a'
    return basename(p)
  },

  async getFileSize(p = null, d = 2, returnBytes = false) {
    if (!p) return returnBytes ? null : 'n/a'
    try {
      const bytes = await api.getFileSize(p)
      if (returnBytes) return bytes
      return formatBytes(bytes, d)
    } catch (e) {
      return returnBytes ? null : 'n/a'
    }
  },

  isFile,
  isPKG,
  extname,
  formatBytes,

  async createItemFromDraggedFile(path) {
    const app = useAppStore()
    return api.createItemFromDraggedFile(path, app.getReadSFOHeader)
  },

  async createItemFromURL(item) {
    return api.createItemFromUrl(item.name, item.url, item.cusa || '')
  },

  async getItemSFO(path) {
    return api.getItemSfo(path)
  },
}

export default fs
