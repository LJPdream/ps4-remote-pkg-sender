import { createApp } from 'vue'
import { createPinia } from 'pinia'
import ElementPlus from 'element-plus'
import 'element-plus/dist/index.css'

import './scss/app.scss'
import App from './App.vue'
import router from './router'
import i18n from './plugins/i18n'
import { installBridge } from './plugins'

const app = createApp(App)

app.use(createPinia())
app.use(router)
app.use(i18n)
app.use(ElementPlus)
installBridge(app)

app.config.errorHandler = (error, vm, info) => {
  console.error('Application global errorHandler:', error, info)
}

window.addEventListener('error', (event) => {
  console.error('Window error:', event.message, event.error)
})

window.addEventListener('unhandledrejection', (event) => {
  console.error('Unhandled rejection:', event.reason)
})

app.mount('#app')
