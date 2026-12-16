import { createRouter, createWebHashHistory } from 'vue-router'

const loadLayoutDefault = () => import('@/layout/DefaultLayout.vue').then((m) => m.default || m)
const loadLayoutFull = () => import('@/layout/FullLayout.vue').then((m) => m.default || m)

const routes = [
  // Default Layout
  {
    path: '/',
    redirect: '/home',
    component: loadLayoutDefault,
    children: [
      { path: 'home', name: 'home', component: () => import('@/pages/Index.vue') },
      { path: 'config', name: 'config', component: () => import('@/pages/Config.vue') },
      { path: 'hb-store', name: 'hb-store', component: () => import('@/pages/HBStore.vue') },
      { path: 'server', name: 'server', component: () => import('@/pages/Server.vue') },
      { path: 'settings', name: 'settings', component: () => import('@/pages/Settings.vue') },
      { path: 'changelog', name: 'changelog', component: () => import('@/pages/Changelog.vue') },
      { path: 'downloads', name: 'download', component: () => import('@/pages/Download.vue') },
      { path: 'user', name: 'user', component: () => import('@/pages/User.vue') },
    ],
  },

  // Full Layout
  {
    path: '/',
    component: loadLayoutFull,
    children: [
      { path: 'window.loader', name: 'window.loader', component: () => import('@/pages/WindowLoader.vue') },
      { path: 'info', name: 'info', component: () => import('@/pages/Info.vue') },
      { path: 'app/server', name: 'server.app', component: () => import('@/pages/app/Server.vue') },
      { path: 'ps4', name: 'ps4', component: () => import('@/pages/ps4/Index.vue') },
    ],
  },

  // Error handling
  {
    path: '/:catchAll(.*)',
    name: 'NotFound',
    component: () => import('@/pages/404.vue'),
  },
]

const router = createRouter({
  history: createWebHashHistory(),
  routes,
})

export default router
