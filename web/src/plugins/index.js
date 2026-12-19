import helper from './helper'
import fs from './fs'
import ps4 from './ps4'
import ps5 from './ps5'
import ps4Goldhen from './ps4_goldhen'
import git from './git'
import { api } from '@/api'

export function installBridge(app) {
  app.config.globalProperties.$helper = helper
  app.config.globalProperties.$fs = fs
  app.config.globalProperties.$ps4 = ps4
  app.config.globalProperties.$ps5 = ps5
  app.config.globalProperties.$ps4_goldhen = ps4Goldhen
  app.config.globalProperties.$git = git
  app.config.globalProperties.$api = api
}
