<template>
  <el-config-provider :locale="elLocale">
    <router-view v-if="ready" :key="$route.fullPath" />
  </el-config-provider>
</template>

<script>
import { ElConfigProvider, ElMessage } from 'element-plus'
import elementEn from 'element-plus/es/locale/lang/en'
import elementZhCn from 'element-plus/es/locale/lang/zh-cn'
import links from './links'
import { api } from '@/api'
import router from '@/router'
import { loadMessages } from '@/plugins/i18n'
import { useAppStore, useQueueStore, useServerStore } from '@/store'

export default {
  name: 'App',
  components: { ElConfigProvider },

  data() {
    return {
      ready: false,
      versions: {
        app: '3.0.0',
        tauri: '',
        os: '',
        arch: '',
        osType: '',
      },
      serverTab: 'server',
      rpsv2: {
        api: null,
        id: null,
      },
      runtimeTimer: null,
      links,
    }
  },

  computed: {
    appStore() {
      return useAppStore()
    },
    elLocale() {
      return this.appStore.config.lang === 'zh-CN' ? elementZhCn : elementEn
    },
    serial() {
      return this.appStore.serial
    },
    style() {
      return this.appStore.getStyle
    },
  },

  watch: {
    style() {
      this.checkColorStyle()
    },
    '$route'(to, from) {
      this.track({
        os: this.versions.osType,
        arch: this.versions.arch,
        hostname: this.serial,
        title: to.name,
        url: to.fullPath,
        referrer: from ? from.fullPath : '',
        language: window.navigator.language,
      })
    },
  },

  async created() {
    this.checkColorStyle()
    const app = this.appStore
    app.bindEvents()
    await app.load()
    if (!app.serial) {
      const serial =
        typeof crypto !== 'undefined' && crypto.randomUUID
          ? crypto.randomUUID()
          : String(Date.now()) + '-' + Math.random().toString(16).slice(2)
      app.setSerial(serial)
    } else {
      console.log('Application Serial ' + app.serial)
    }
    app.started()
    loadMessages(app.config.lang)
    this.ready = true
    this.$watch(
      () => this.appStore.config.lang,
      (locale) => loadMessages(locale)
    )
    this.bindEvents()
    this.applyPlatform()
    this.addDependencies()
    this.checkColorStyle()
  },

  mounted() {
    const queue = useQueueStore()
    const server = useServerStore()
    queue.bindEvents()
    queue.load()
    server.bindEvents()
    server.refreshStatus()
    this.runtimeTimer = setInterval(() => {
      this.appStore.addTime()
    }, 1000)
  },

  beforeUnmount() {
    if (this.runtimeTimer) {
      clearInterval(this.runtimeTimer)
      this.runtimeTimer = null
    }
  },

  methods: {
    bindEvents() {
      api.onEvent('main-route', (data) => {
        if (data === 'server') this.move({ name: 'server' })
        else this.move({ name: 'home' })
      })
      api.onEvent('download-complete', (path) => {
        ElMessage({ type: 'success', message: `Download finished: ${path}` })
      })
      api.onEvent('download-error', (err) => {
        ElMessage({ type: 'error', message: `Download failed: ${err}` })
      })
      api.onEvent('download-finished', (payload) => {
        if (payload && payload.success)
          ElMessage({ type: 'success', message: `Download finished: ${payload.path || payload.url}` })
        else
          ElMessage({ type: 'error', message: `Download failed: ${payload && payload.url ? payload.url : ''}` })
      })
    },

    async applyPlatform() {
      try {
        const info = await api.platformInfo()
        this.versions.tauri = info?.tauri || info?.version || ''
        this.versions.arch = info?.arch || ''
        this.versions.osType = info?.osType || info?.platform || ''
        this.versions.os = `${info?.osType || ''} ${info?.osRelease || ''}`.trim()
      } catch (e) {
        console.log('platform info unavailable', e)
      }
    },

    async addDependencies() {
      try {
        const data = await api.invoke('tracking_config')
        if (!data || !data.src) return
        this.rpsv2.id = data.id || null
        const analytics = document.createElement('script')
        analytics.defer = false
        analytics.src = data.src
        analytics.setAttribute('data-website-id', data.id || '')
        analytics.setAttribute('data-host-url', data['data-host-url'] || '')
        analytics.setAttribute('data-auto-track', 'false')
        document.head.appendChild(analytics)
      } catch (e) {
        console.log('Error in fetching rpsv2 configs', e)
      }
    },

    checkColorStyle() {
      const html = document.documentElement
      html.classList.remove('dark', 'light', 'pureblack')
      html.classList.add(this.style || 'light')
    },

    open(url) {
      api.openExternal(url)
    },

    openWithAutoclose(url) {
      api.openDownloadWindow(url)
    },

    downloadDirect(url) {
      if (!url) return
      api.downloadDirect(url)
    },

    getImage(img) {
      return `/assets/${img}`
    },

    sendServer(msg) {
      if (msg === 'refresh') return useServerStore().restartServer(this.appStore.server.ip, parseInt(String(this.appStore.server.port), 10))
      if (msg === 'start') return useServerStore().startServer(this.appStore.server.ip, parseInt(String(this.appStore.server.port), 10))
      if (msg === 'stop') return useServerStore().stopServer()
    },

    openServer() {
      api.showWindow('server')
    },

    show(data) {
      api.showWindow(data)
    },

    sendMain(msg) {
      console.log('sending to main', msg)
    },

    sendPS4(msg) {
      api.ps4Log(msg)
    },

    notify(data) {
      api.notify(data.title, data.body)
    },

    log(msg = '', data = {}, type = 'log') {
      api.ps4Log({ time: Date.now(), msg, data, type })
    },

    track(data = {}) {
      if (window.umami) {
        window.umami.track((props) => ({ ...props, ...data }))
      }
    },

    move(params) {
      const from = this.$route.fullPath
      const to = this.$router.resolve(params).fullPath
      if (from === to) return
      this.$router.push(params)
    },
  },
}
</script>
