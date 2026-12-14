import Vue from 'vue'
import store from '@/store'
import VueI18n from 'vue-i18n'
import ElementLocale from 'element-ui/lib/locale'
import elementEn from 'element-ui/lib/locale/lang/en'
import elementZhCN from 'element-ui/lib/locale/lang/zh-CN'

Vue.use(VueI18n)

export const SUPPORTED_LOCALES = ['en', 'zh-CN']

const elementLocales = {
  'en': elementEn,
  'zh-CN': elementZhCN,
}

const i18n = new VueI18n({
  locale: 'en',
  fallbackLocale: 'en',
  messages: {}
})

export function normalizeLocale (locale) {
  return SUPPORTED_LOCALES.includes(locale) ? locale : 'en'
}

/**
 * @param {String} locale
 */
export async function loadMessages (locale) {
  locale = normalizeLocale(locale)

  if (Object.keys(i18n.getLocaleMessage(locale)).length === 0) {
    const messages = await import(/* webpackChunkName: "lang-[request]" */ `@/lang/${locale}`)
    i18n.setLocaleMessage(locale, messages.default || messages)
  }

  if (i18n.locale !== locale) {
    i18n.locale = locale
  }

  if (store.state.lang && store.state.lang.locale !== locale) {
    store.dispatch('lang/setLocale', { locale })
  }

  if (elementLocales[locale]) {
    ElementLocale.use(elementLocales[locale])
  }
}

// The selected language is stored in the persisted app config (Settings -> Language).
loadMessages(store.state.app.config.lang)

store.watch(
  state => state.app.config.lang,
  locale => { loadMessages(locale) }
)

export default i18n
