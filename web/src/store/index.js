import { defineStore } from 'pinia'
import { api } from '@/api'
import { defaultConfig, defaultPs4, defaultServer, fromRustConfig, toRustConfig } from '@/api/config'
import { pushCapped, DEFAULT_SERVER_LOG_LIMIT } from '@/utils/list'

let appSaveTimer = null
let appEventsBound = false
let serverEventsBound = false
let queueEventsBound = false

export const useAppStore = defineStore('app', {
  state: () => ({
    time: 0,
    started: 0,
    serial: null,
    config: defaultConfig(),
    server: defaultServer(),
    ps4: defaultPs4(),
  }),
  getters: {
    isPS5: (state) => state.ps4.app === 'etaHEN',
    getPS4TargetApp: (state) => state.ps4.app,
    getPS4IP: (state) => state.ps4.ip + ':' + state.ps4.port,
    getPS4Timeout: (state) => state.ps4.timeout,
    getServerIP: (state) => state.server.ip + ':' + state.server.port,
    getPrefixFullPath: (state) => state.server.prependFullPath,
    getReadSFOHeader: (state) => state.server.readSFOHeader,
    getStyle: (state) => state.config.style,
    version: () => '3.0.0',
  },
  actions: {
    bindEvents() {
      if (appEventsBound) return
      appEventsBound = true
      api.onEvent('config-changed', () => {
        this.load()
      })
    },
    async load() {
      try {
        const dto = await api.configLoad()
        const mapped = fromRustConfig(dto)
        this.config = mapped.config
        this.serial = mapped.serial
        this.server = mapped.server
        this.ps4 = mapped.ps4
      } catch (e) {
        console.error('config load failed', e)
      }
    },
    scheduleSave() {
      if (appSaveTimer) clearTimeout(appSaveTimer)
      appSaveTimer = setTimeout(() => {
        appSaveTimer = null
        this.save()
      }, 500)
    },
    async save() {
      try {
        await api.configSave(toRustConfig(this.$state))
      } catch (e) {
        console.error('config save failed', e)
      }
    },
    setServer(server) {
      this.server = { ...this.server, ...(server || {}) }
      this.scheduleSave()
    },
    setPs4(ps4) {
      this.ps4 = { ...this.ps4, ...(ps4 || {}) }
      this.scheduleSave()
    },
    setConfig(patch) {
      this.config = { ...this.config, ...(patch || {}) }
      this.scheduleSave()
    },
    setSerial(serial) {
      this.serial = serial
      this.scheduleSave()
    },
    resetServer() {
      this.server = defaultServer()
      this.ps4 = defaultPs4()
      this.scheduleSave()
    },
    resetConfig() {
      this.config = defaultConfig()
      this.scheduleSave()
    },
    toggleQueueScanner() {
      this.server.enableQueueScanner = !this.server.enableQueueScanner
      this.scheduleSave()
    },
    addTime() {
      this.time++
    },
    started() {
      this.started++
    },
  },
})

export const useServerStore = defineStore('server', {
  state: () => ({
    files: [],
    draggedFiles: [],
    draggedServingFiles: [],
    serverFiles: [],
    servingFiles: [],
    routes: [],
    logs: [],
    status: 'stopped',
    error: '',
    loading: false,
    app: null,
  }),
  getters: {
    findFile: (state) => (file) => {
      if (file.type === 'dragged') {
        return state.draggedServingFiles.find((x) => x.path === file.path)
      }
      return state.servingFiles.find((x) => x.path === file.path)
    },
  },
  actions: {
    bindEvents() {
      if (serverEventsBound) return
      serverEventsBound = true
      api.onEvent('server-status', (payload) => {
        if (!payload) return
        this.status = payload.status || this.status
        this.error = payload.error || ''
      })
      api.onEvent('server-log', (payload) => {
        const message = typeof payload === 'string' ? payload : payload?.message || JSON.stringify(payload)
        this.addLog(message)
      })
      api.onEvent('server-files-changed', (payload) => {
        this.applyLists(payload)
      })
    },
    applyLists(res) {
      if (!res) return
      this.servingFiles = res.servingFiles || []
      this.draggedServingFiles = res.draggedServingFiles || []
      this.routes = res.routes || []
    },
    async loadFiles(path) {
      if (!path) return
      const app = useAppStore()
      this.loading = true
      try {
        const files = await api.scanLibrary({
          basePath: path,
          scanSubdir: app.server.scan_subdir,
          readSfo: app.server.readSFOHeader,
          shouldPrefix: app.server.prependFullPath,
        })
        this.serverFiles = files
        const res = await api.serverSetBaseFiles(files)
        this.applyLists(res)
      } catch (e) {
        console.error('loadFiles failed', e)
        this.addLog(String(e))
      } finally {
        this.loading = false
      }
    },
    async updateRoutes() {
      try {
        const res = await api.serverRefreshLists()
        this.applyLists(res)
      } catch (e) {
        console.error('updateRoutes failed', e)
      }
    },
    async setDraggedFiles(files) {
      this.draggedFiles = files || []
      try {
        const res = await api.serverSetDraggedFiles(this.draggedFiles)
        this.applyLists(res)
      } catch (e) {
        console.error('setDraggedFiles failed', e)
      }
    },
    async addDraggedPaths(paths) {
      try {
        const res = await api.serverAddDraggedPaths(paths || [])
        this.applyLists(res)
        return res?.draggedServingFiles || []
      } catch (e) {
        console.error('addDraggedPaths failed', e)
        return []
      }
    },
    async startServer(ip, port) {
        const cleanIp = String(ip || '').trim()
        if (!cleanIp || !Number.isInteger(port) || port < 1 || port > 65535) {
            this.status = 'error'
            this.error = 'Server IP and port must be set'
            this.addLog(this.error)
            return
        }
        try {
            await api.serverStart(cleanIp, port)
        } catch (e) {
            this.status = 'error'
            this.error = String(e)
        this.addLog(String(e))
      }
    },
    async stopServer() {
      try {
        await api.serverStop()
      } catch (e) {
        this.addLog(String(e))
      }
    },
    async restartServer(ip, port) {
        const cleanIp = String(ip || '').trim()
        if (!cleanIp || !Number.isInteger(port) || port < 1 || port > 65535) {
            this.status = 'error'
            this.error = 'Server IP and port must be set'
            this.addLog(this.error)
            return
        }
        try {
            await api.serverRestart(cleanIp, port)
        } catch (e) {
            this.status = 'error'
            this.error = String(e)
        this.addLog(String(e))
      }
    },
    async refreshStatus() {
      try {
        const st = await api.serverStatus()
        this.status = st?.status || 'stopped'
        this.error = st?.error || ''
      } catch (e) {
        console.error(e)
      }
    },
    addLog(message) {
      pushCapped(this.logs, { time: Date.now(), message }, DEFAULT_SERVER_LOG_LIMIT)
    },
    resetLogs() {
      this.logs = []
    },
    setStatus(status) {
      this.status = status
    },
    setServerFiles(files) {
      this.serverFiles = files
    },
    setServingFiles(files) {
      this.servingFiles = files
    },
    setRoutes(routes) {
      this.routes = routes
    },
  },
})

export const useQueueStore = defineStore('queue', {
  state: () => ({
    queue: [],
    installed: [],
    tasks: [],
    logs: [],
  }),
  getters: {
    isInQueue: (state) => (file) => state.queue.find((x) => x.path === file.path),
    isInQueueUnique: (state) => (file) => state.queue.find((x) => x.path === file.path),
    isInstalled: (state) => (file) => state.installed.find((x) => x.path === file.path),
  },
  actions: {
    async load() {
      try {
        const st = await api.queueGetState()
        this.queue = st?.queue || []
        this.installed = st?.installed || []
      } catch (e) {
        console.error('queue load failed', e)
      }
    },
    bindEvents() {
      if (queueEventsBound) return
      queueEventsBound = true
      api.onEvent('queue-changed', (st) => {
        if (st && Array.isArray(st.queue)) {
          this.queue = st.queue
          this.installed = st.installed || []
        }
      })
    },
    async addToQueue(file) {
      await api.queueAdd(file)
    },
    async removeFromQueue(file) {
      await api.queueRemove(file)
    },
    async start(file) {
      return api.queueStart(file)
    },
    async pause(file) {
      return api.queuePause(file)
    },
    async stop(file) {
      return api.queueStop(file)
    },
    async resume(file) {
      return api.queueResume(file)
    },
    async unregister(file) {
      return api.queueUnregister(file)
    },
    async checkInstalled(file) {
      return api.queueIsInstalled(file)
    },
    async findTask(file) {
      return api.queueFind(file)
    },
    async fetchTaskInfo(file) {
      return api.queueFetchTaskInfo(file)
    },
    async resetAll() {
      await api.queueResetAll()
    },
    async resetInstalled() {
      await api.queueResetInstalled()
    },
    async clearFinished() {
      await api.queueClearFinished()
    },
    async setScanner(enabled) {
      await api.queueSetScanner(enabled)
    },
    async scannerNext() {
      return api.queueScannerNext()
    },
    addLog(log) {
      pushCapped(this.logs, log, DEFAULT_SERVER_LOG_LIMIT)
    },
  },
})

export const useLangStore = defineStore('lang', {
  state: () => ({
    locale: 'en',
    locales: ['de', 'en', 'zh-CN'],
  }),
  getters: {
    getLocale: (state) => state.locale,
    getLocales: (state) => state.locales,
  },
  actions: {
    setLocale(locale) {
      this.locale = locale
    },
  },
})
