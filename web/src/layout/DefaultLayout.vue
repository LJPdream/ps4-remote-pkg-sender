<template>
<el-container>
      <el-header>
          <TitleBar />

          <el-menu :default-active="activeMenu" mode="horizontal" ref="menu" @select="handleSelect">
              <el-menu-item index="/home" ref="home">{{ $t('layout.processingCenter') }}</el-menu-item>

              <el-menu-item index="/server" ref="server">{{ $t('layout.server') }}</el-menu-item>

              <el-menu-item index="/hb-store" v-if="config.useHB">HB-Store</el-menu-item>

              <el-menu-item index="/config">{{ $t('layout.config') }}</el-menu-item>

              <el-sub-menu index="miscs">
                  <template #title>{{ $t('layout.miscs') }}</template>

                  <el-menu-item index="/downloads">{{ $t('layout.downloads') }}</el-menu-item>
                  <el-menu-item index="/changelog">{{ $t('layout.changelog') }}</el-menu-item>

                  <div style="background: #ddd; height: 1px; margin: 5px 0px" />

                  <el-menu-item index="misc-troubleshoot" @click="$root.open(links.troubleshoot)">{{ $t('layout.troubleshootingGuide') }}</el-menu-item>

                  <div style="background: #ddd; height: 1px; margin: 5px 0px" />

                  <el-menu-item index="misc-github" @click="$root.open(links.github_repo)">{{ $t('layout.githubRepo') }}</el-menu-item>
                  <el-menu-item index="misc-report" @click="$root.open(links.report_issue)">{{ $t('layout.reportIssue') }}</el-menu-item>
              </el-sub-menu>

              <el-menu-item index="/settings">{{ $t('layout.settings') }}</el-menu-item>

              <div class='top_right_header'>
                  <el-button size="small" round @click="move({ name: 'user' })"> <i class="fa fa-user" style="margin-right: 5px" /> {{ $t('layout.supportFeatures') }} </el-button>

                  <el-badge :is-dot="true" value="new" :hidden="!newVersionAvailable" class="sync_icon">
                      <div class="" @click="checkUpdate">
                          <i class="fa fa-sync-alt" />
                      </div>
                  </el-badge>

                  <el-dropdown class="window_dropdown" @command="handleViewCallback">
                    <i class="fa fa-folder-open" />
                    <template #dropdown>
                      <el-dropdown-menu>
                        <el-dropdown-item command="server"> {{ $t('layout.openLocalServer') }} </el-dropdown-item>
                        <el-dropdown-item command="ps4"> {{ $t('layout.openPlaystationApiLogs') }} </el-dropdown-item>
                        <el-dropdown-item command="info"> {{ $t('layout.info') }} </el-dropdown-item>
                      </el-dropdown-menu>
                    </template>
                  </el-dropdown>

                  <div class='close_application' @click="closeApplicationRequest">
                      <i class="fa fa-power-off" />
                  </div>
              </div>

          </el-menu>
      </el-header>

      <el-main class="main_view" ref="main">
          <div class="main_content_offset" />

          <DragAndDrop :files="draggedFiles" @close="showDragAndDropOverlay = false" v-if="showDragAndDropOverlay" />

          <router-view />

          <div style="margin-top: 100px; display:block;">
              <transition name="el-zoom-in-bottom">
                <el-button round class="scrollToTop" @click="scrollToTop" v-show="scrollOffset < scrollPosition"> <i class="fa fa-arrow-up" style="margin-right: 5px" /> {{ $t('layout.backToTop') }} </el-button>
              </transition>
          </div>

          <LatestVersionInfo ref="LatestVersionInfo" />
      </el-main>

</el-container>
</template>

<script>
import links from '@/links'
import { api } from '@/api'
import { useAppStore, useServerStore } from '@/store'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import TitleBar from '@/components/TitleBar.vue'
import DragAndDrop from '@/components/DragAndDrop.vue'
import LatestVersionInfo from '@/components/LatestVersionInfo.vue'

export default {
  name: 'DefaultLayout',

  components: {
    TitleBar,
    DragAndDrop,
    LatestVersionInfo,
  },

  data(){ return {
      links,
      scrollOffset: 500,
      scrollPosition: 0,
      newVersionAvailable: true,
      showDragAndDropOverlay: false,
      draggedFiles: [],
      unlistenDragDrop: null,
  }},

  computed: {
      appStore(){ return useAppStore() },
      serverStore(){ return useServerStore() },
      config(){ return this.appStore.config },
      activeMenu(){ return this.$route.path },
  },

  mounted(){
      this.autoCheckUpdate()
      window.addEventListener('scroll', this.scroll)
      this.setupDragAndDrop()
  },

  beforeUnmount(){
      window.removeEventListener('scroll', this.scroll)
      if( this.unlistenDragDrop )
          this.unlistenDragDrop()
  },

  methods: {
      async setupDragAndDrop(){
          try {
              const unlisten = await getCurrentWebview().onDragDropEvent((event) => {
                  const payload = event && event.payload ? event.payload : null
                  if( !payload ) return

                  if( payload.type === 'enter' || payload.type === 'over' ){
                      this.showDragAndDropOverlay = true
                      if( Array.isArray(payload.paths) && payload.paths.length )
                          this.draggedFiles = payload.paths
                  }

                  if( payload.type === 'drop' ){
                      this.handleDroppedPaths(payload.paths || [])
                  }

                  if( payload.type === 'leave' ){
                      this.showDragAndDropOverlay = false
                      this.draggedFiles = []
                  }
              })

              if( typeof unlisten === 'function' )
                  this.unlistenDragDrop = unlisten
          }
          catch(e){
              console.log('Drag and Drop is not available', e)
          }
      },

      async handleDroppedPaths(paths = []){
          const droppedPaths = paths || []

          if( droppedPaths.length === 0 ){
              this.showDragAndDropOverlay = false
              this.draggedFiles = []
              return
          }

          let items = []
          for( const p of droppedPaths ){
              try {
                  items.push(await this.$fs.createItemFromDraggedFile(p))
              }
              catch(e){
                  console.log('Cannot create dragged item for ' + p, e)
              }
          }

          if( items.length === 0 ){
              this.showDragAndDropOverlay = false
              this.draggedFiles = []
              this.$message({ type: 'info', message: this.$t('layout.noPkgFiles') })
              return
          }

          const pathMap = new Map()
          for( const obj of (this.serverStore.draggedFiles || []) )
              pathMap.set(obj.path, obj)
          for( const obj of items )
              pathMap.set(obj.path, obj)

          const merged = Array.from(pathMap.values())
          await this.serverStore.setDraggedFiles(merged)

          this.$root.serverTab = 'dragged'
          this.showDragAndDropOverlay = false
          this.draggedFiles = []
      },

      move(params){
         let from  = this.$route.fullPath
         let to    = this.$router.resolve(params).fullPath

         if(from === to) {
             return
         }

         this.$router.push(params)
         if( this.$refs.menu && params && params.path )
             this.$refs.menu.activeIndex = params.path
      },

      handleSelect(val){
          // Navigation for internal routes; external misc entries are handled by their own click handlers.
          if( typeof val === 'string' && val.startsWith('/') )
              this.$router.push(val).catch(() => {})
      },

      openLink(link){
          api.openExternal(link)
      },

      closeApplicationRequest(){
          this.$confirm(this.$t('layout.closeDialogMessage'), this.$t('layout.closeDialogTitle'), {
            confirmButtonText: this.$t('common.ok'),
            cancelButtonText: this.$t('common.cancel'),
            type: 'warning',
            center: true
          }).then(() => {
              api.quitApp()
          }).catch(() => {

          });
      },

      handleViewCallback(view){
          this.$root.show(view)
      },

      scroll(e){
          this.scrollPosition = window.pageYOffset
      },

      scrollToTop(){
          window.scrollTo({
              top: 0,
              left: 0,
              behavior: 'smooth'
          })
      },

      async checkUpdate(){
          try {
              let release = await this.$git.getLatestRelease()
              if(!release) return

              this.$refs.LatestVersionInfo.open(release)
              this.newVersionAvailable = false
          }
          catch(e){
              console.log('Update check failed', e)
          }
      },

      async autoCheckUpdate(){
          try {
              let release = await this.$git.getLatestRelease()
              if(!release) return

              let version = this.$git.getVersion(release)
              let current = this.$root.versions.app
              let compare = this.$git.compareVersion(current, version)

              if(compare == -1){
                  this.newVersionAvailable = true
                  if( this.$refs.LatestVersionInfo )
                      this.$refs.LatestVersionInfo.open(release)
              }
              else {
                  this.newVersionAvailable = false
              }
          }
          catch(e){
              console.log('Auto update check failed', e)
          }
      },

  }
}
</script>

<style lang="scss" scoped>

</style>
