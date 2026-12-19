<template>
<div>
    <h2>{{ $t('serverWindow.serverApplication') }} </h2>

    <el-tabs v-model="tab">
      <el-tab-pane :label="$t('serverWindow.log')" name="logs">
          <Logs />
      </el-tab-pane>
      <el-tab-pane :label="$t('serverWindow.servingFiles')" name="serverFiles">
          <Files type="server" />
      </el-tab-pane>
      <el-tab-pane :label="$t('serverWindow.draggedFiles')" name="draggedFiles">
          <Files type="dragged" />
      </el-tab-pane>
      <el-tab-pane :label="$t('serverWindow.routes')" name="routes">
          <Routes />
      </el-tab-pane>
      <el-tab-pane :label="$t('serverWindow.debug')" name="debug">
          <Debug @startServer="startServer" @stopServer="stopServer" @restartServer="restartServer" @hearthbeat="checkHeathbeat" />
      </el-tab-pane>
    </el-tabs>

</div>
</template>

<script>
import { useAppStore, useServerStore } from '@/store'

import Logs from './components/Logs.vue'
import Files from './components/Files.vue'
import Debug from './components/Debug.vue'
import Routes from './components/Routes.vue'

export default {
    name: 'Server',

    components: {
        Logs,
        Files,
        Debug,
        Routes,
    },

    data(){ return {
        tab: 'logs',
    }},

    computed: {
        appStore(){ return useAppStore() },
        serverStore(){ return useServerStore() },
        config(){ return this.appStore },
        base_path(){ return this.appStore.server.base_path },
        ip(){ return this.appStore.server.ip },
        port(){ return this.appStore.server.port },
        draggedFiles(){ return this.serverStore.draggedFiles },
        draggedServingFiles(){ return this.serverStore.draggedServingFiles },
        serverFiles(){ return this.serverStore.serverFiles },
        servingFiles(){ return this.serverStore.servingFiles },
        status(){ return this.serverStore.status },
        app(){ return this.serverStore.app },
        hb(){
            return 'http://' + this.ip + ':' + this.port + '/hb'
        }
    },

    async mounted(){
        this.serverStore.resetLogs()
        this.serverStore.setServerFiles([])

        await this.loadBasePathFiles()
        await this.startServer()
        await this.serverStore.refreshStatus()
    },

    methods: {
        async loadBasePathFiles(){
            if(this.config.server.auto_scan_on_startup)
              await this.serverStore.loadFiles(this.config.server.base_path)
        },

        async startServer(){
            const target = this.serverTarget()
            if(!target) return
            await this.serverStore.startServer(target.ip, target.port)
        },

        async stopServer(){
            let log = this.$t('serverWindow.closingServer')
            this.serverStore.addLog(log)

            await this.serverStore.stopServer()
            this.serverStore.addLog(this.$t('serverWindow.serverClosed'))
        },

        async restartServer(){
            this.serverStore.addLog(this.$t('serverWindow.restartingServer'))
            const target = this.serverTarget()
            if(!target) return
            await this.serverStore.restartServer(target.ip, target.port)
        },

        serverTarget(){
            const ip = String(this.ip || '').trim()
            const port = parseInt(String(this.port), 10)
            if( !ip || !Number.isInteger(port) || port < 1 || port > 65535 ){
                const error = this.$t('serverWindow.serverCannotStart')
                this.serverStore.addLog(error)
                this.$message({ type: 'warning', message: error })
                return null
            }
            return { ip, port }
        },

        checkHeathbeat(){
            this.open(this.hb)
        },

        open(path){
            if( this.$root && typeof this.$root.openWithAutoclose === 'function' )
                this.$root.openWithAutoclose(path)
        },

    }
}
</script>

<style lang="css" scoped>
</style>
