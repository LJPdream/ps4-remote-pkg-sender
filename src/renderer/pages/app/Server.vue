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
import fs from 'fs'
import { promises as fsp } from 'fs'
import path from 'path'
import { get, sync } from 'vuex-pathify'
import { shell, ipcRenderer } from 'electron'

import express from 'express'
import http from 'http'

import Logs from './components/Logs'
import Files from './components/Files'
import Debug from './components/Debug'
import Routes from './components/Routes'
import { FileRouteTable } from '../../../shared/route-table.js'
import { createFileHandler } from '../../../shared/file-handler.js'
import { readPkgInfo } from '../../../shared/pkg-info.js'
import { ByteLruCache } from '../../../shared/icon-cache.js'

const iconCache = new ByteLruCache()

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
        run: 0,
        host: {
            app: null,
            server: null,
            router: null,
            table: null,
        }
    }},

    mounted(){
        this.registerChannel()

        this.$store.dispatch('server/resetLogs')
        this.$store.dispatch('server/setServerFiles', [])

        this.loadBasePathFiles()
        this.createServer()
        this.startServer()
    },

    computed: {
        config: get('app'),
        base_path: get('app/server.base_path'),
        ip: get('app/server.ip'),
        port: get('app/server.port'),
        draggedFiles: get('server/draggedFiles'),
        draggedServingFiles: get('server/draggedServingFiles'),
        serverFiles: get('server/serverFiles'),        
        servingFiles: get('server/servingFiles'),
        status: sync('server/status'),
        app: get('server/app'),
        hb(){
            return 'http://' + this.ip + ':' + this.port + '/hb'
        }
    },

    watch: {
        // 'base_path'(){
        //     this.addFilesFromBasePath()
        // },

        'serverFiles'(o, n){
            console.log("::server | serverFiles changed", this.run, o, n)
            this.run++
            if(this.run <=2){
                return
            }
            this.$store.dispatch('server/addLog', "Server files has been changed. Reload files.")
            this.createPaths()
        },

        'draggedFiles'(o,n){
            console.log("::server | draggedFiles changed")
            this.$store.dispatch('server/addLog', "Dragged files has been changed. Reload files.")
            this.createPaths()
        }
    },

    methods: {
        registerChannel(){
            ipcRenderer.on('server', (event, data) => {
                console.log("ipc channel | server ", data)                

                if(data == 'refresh')
                  this.restartServer()

                if(data == 'start')
                  this.startServer()

                if(data == 'stop')
                  this.stopServer()

                if(data == 'toggle'){
                    if(this.status == 'running')
                      this.stopServer()
                    else
                      this.startServer()
                }
            })
        },

        loadBasePathFiles(){
            if(this.config.server.auto_scan_on_startup)
              this.$store.dispatch('server/loadFiles', this.config.server.base_path)
        },

        createServer(){
            const app = express();
            // const server = http.createServer(app);

            this.host.app = app
            this.host.router = express.Router()
            this.host.table = new FileRouteTable()
            // this.host.server = server

            // Routes are registered exactly once. The file list is served through
            // one catch-all route backed by a Map (see createPaths), instead of
            // rebuilding the express Router and registering 2N routes per file.
            this.addCORSHandler()
            this.addHearthbeatEndpoint()
            this.addFileRoute()
            this.addRouterMiddleware()

            this.$store.dispatch('server/addLog', "Created Server and Router")
        },

        restartServer(){
            this.$root.sendMain(this.$t('serverWindow.restartingServer'))
            this.stopServer()
            this.startServer()
        },

        async startServer(){
            // console.log(this.ip, this.ip.length, this.port, this.port.length)
            if(this.ip.length == 0 || this.port.length == 0){
                let error = this.$t('serverWindow.serverCannotStart')
                this.$store.dispatch('server/addLog', error)
                this.$root.sendMain(error)
                // this.$message({ type: 'warning', message: error });
                return
            }

            this.host.server = await this.host.app.listen(this.port, () => {
                this.$store.dispatch('server/addLog', this.$t('serverWindow.serverRunning', { ip: this.ip, port: this.port }))
                this.$store.dispatch('server/setStatus', 'running')
                this.createPaths()
            })
            .on('error', (e) => {
                // console.log({ ...e })
                if(e.errno === 'EADDRINUSE'){
                  let error = this.$t('serverWindow.portInUse', { port: this.port })
                  this.$root.sendMain(error)
                  this.$store.dispatch('server/addLog', error)
                }
                else {
                  this.$root.sendMain(e)
                  this.$store.dispatch('server/addLog', this.$t('serverWindow.listeningError', { ip: this.ip, port: this.port, errno: e.errno }))
                }

                this.$store.dispatch('server/setStatus', 'error')
            })
        },

        async stopServer(){
            let log = this.$t('serverWindow.closingServer')
            this.$store.dispatch('server/addLog', log)

            if(this.host.server)
              await this.host.server.close(() => {
                  this.$store.dispatch('server/addLog', this.$t('serverWindow.serverClosed'))
                  this.$store.dispatch('server/setStatus', 'stopped')
              })
            else
              this.$store.dispatch('server/addLog', this.$t('serverWindow.serverCannotClose'))
        },

        addCORSHandler(){
            this.host.app.use((req, res, next) => {
                res.setHeader('Access-Control-Allow-Origin', '*')
                res.setHeader('Access-Control-Allow-Methods', 'GET, POST, OPTIONS, PUT, PATCH, DELETE');
                // res.setHeader('Access-Control-Allow-Headers', 'X-Requested-With,content-type');
                // res.setHeader('Access-Control-Allow-Credentials', true);
                next()
            })
        },

        addRouterMiddleware(){
            this.host.app.use((req, res, next) => {
                this.host.router(req, res, next)
            })
        },

        createPaths(){
            // Rebuild only the lookup table, never the express Router.
            const table = new FileRouteTable()
            const servingFiles = this.buildServingFiles(this.serverFiles, '', table)
            const draggedServingFiles = this.buildServingFiles(this.draggedFiles, 'dragged/', table)
            this.host.table = table

            this.$store.dispatch('server/setServingFiles', servingFiles)
            this.$store.dispatch('server/setDraggedServingFiles', draggedServingFiles)
            this.$store.dispatch('server/setRoutes', table.list(['/hb']))
        },

        addHearthbeatEndpoint(){
            this.$store.dispatch('server/addLog', "Create Hearthbeat endpoint")
            this.host.router.get('/hb', (request, response) => {
                response.status(200).json({
                    remoteAddress: request.connection.remoteAddress,
                    remotePort: request.connection.remotePort,
                    localAddress: request.connection.localAddress,
                    localPort: request.connection.localPort,
                    message: this.$t('serverWindow.congratzHeartbeat')
                })
            })
        },

        addFileRoute(){
            const handler = createFileHandler(
                () => this.host.table,
                (file, request, response) => this.fileImageCallbackResponse(file, request, response)
            )
            this.host.router.get('*', handler)
        },

        buildServingFiles(files, prefix, table){
            return (files || []).map( file => {
                if( prefix )
                    file = { ...file, patchedFilename: prefix + file.patchedFilename }

                this.prepareFileEndpoint(file)
                table.add(file)
                return file
            })
        },

        prepareFileEndpoint(file){
            // Validate a couple states
            let inQueue = this.$store.getters['queue/isInQueue'](file)
            let isInstalled = this.$store.getters['queue/isInstalled'](file)

            file.url    = 'http://' + this.ip + ':' + this.port + '/' + file.patchedFilename
            file.image  = file.url + '/icon0.png'
            file.status = 'serving'

            if(inQueue)
              file.status = 'in queue'

            if(isInstalled)
              file.status = 'installed'

            return file
        },

        async fileImageCallbackResponse(file, request, response){
            try {
                const stats = await fsp.stat(file.path)
                const cacheKey = `${file.path}|${stats.mtimeMs}|${stats.size}`
                let image = iconCache.get(cacheKey)

                if( !image ){
                    const info = await readPkgInfo(file.path, { generateParamSfo: false, generateIcon0: true })
                    image = info.icon0Raw
                    if( image )
                        iconCache.set(cacheKey, image)
                }

                if( !image ){
                    response.status(404).json({ error: 'icon0.png not found', time: Date.now() })
                    return
                }

                response.writeHead(200, { 'Content-Type': 'image/png' })
                response.end(image, 'binary')
            }
            catch (e){
                console.error(e)
                response.status(404).json({
                    error: String(e && e.message ? e.message : e),
                    time: Date.now()
                })
            }
        },

        checkHeathbeat(){
            this.open(this.hb)
        },

        open(path){
            window.open(path)
        },

    }
}
</script>

<style lang="css" scoped>
</style>
