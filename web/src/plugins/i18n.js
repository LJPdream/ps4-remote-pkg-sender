import { createI18n } from 'vue-i18n'
import en from '@/lang/en.json'
import zhCN from '@/lang/zh-CN.json'

export const SUPPORTED_LOCALES = ['en', 'zh-CN']

const i18n = createI18n({
  legacy: true,
  locale: 'en',
  fallbackLocale: 'en',
  messages: {
    en,
    'zh-CN': zhCN,
  },
})

export function normalizeLocale(locale) {
  return SUPPORTED_LOCALES.includes(locale) ? locale : 'en'
}

export function loadMessages(locale) {
  const normalized = normalizeLocale(locale)
  if (i18n.global.locale !== normalized) {
    i18n.global.locale = normalized
  }
  return normalized
}

export default i18n
