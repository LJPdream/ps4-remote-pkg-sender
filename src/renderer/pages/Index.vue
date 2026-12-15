<template>
<div class="ProcessView">

<el-row style="margin-bottom: 20px;">
    <el-col :span="20">
        <el-dropdown @command="handleDropdownCommand" style="margin-right: 10px">
        <el-button size="small" icon="el-icon-refresh-left" >
            {{ $t('processing.resetOptions') }} <i class="el-icon-arrow-down el-icon--right"></i>
        </el-button>
        <el-dropdown-menu slot="dropdown">
            <el-dropdown-item icon="el-icon-refresh-left" command="resetAll">{{ $t('processing.resetQueueTasksInstalled') }}</el-dropdown-item>
            <el-dropdown-item icon="el-icon-refresh-left" command="resetInstalled">{{ $t('processing.resetInstalled') }}</el-dropdown-item>
            <el-dropdown-item icon="el-icon-refresh-left" command="clearFinishedFiles">{{ $t('processing.removeFinishedFiles') }}</el-dropdown-item>
        </el-dropdown-menu>
        </el-dropdown>

        <el-dropdown @command="handleDropdownCommand" style="margin-right: 10px">
        <el-button size="small" icon="el-icon-check" >
            {{ $t('processing.checkOptions') }} <i class="el-icon-arrow-down el-icon--right"></i>
        </el-button>
        <el-dropdown-menu slot="dropdown">
            <el-dropdown-item icon="fa fa-server" command="checkHB">{{ $t('processing.checkLocalServer') }}</el-dropdown-item>
            <el-dropdown-item icon="fab fa-playstation" command="checkPS4">{{ $t('processing.checkPlaystation') }}</el-dropdown-item>
        </el-dropdown-menu>
        </el-dropdown>

        <el-button size="small" icon="el-icon-link" @click="openAddFileDialog" v-if="app.config.enableExternalLinks"> {{ $t('processing.addUrl') }} </el-button>

        <el-button size="small" icon="el-icon-sync" :type="queueScanner ? 'success active' : ' active'" @click="toggleQueueScanner"> {{ $t('processing.queueScanner') }} </el-button>
        <el-button size="small" icon="fa fa-play" @click="handleQueueScannerNextItem" v-if="queueScanner"> {{ $t('processing.autostart') }} </el-button>

        <el-button size="small" @click="test" v-if="false">{{ $t('processing.test') }} </el-button>
    </el-col>
    <el-col :span="4">
        <el-input v-model="search" size="small" :placeholder="$t('common.search')" prefix-icon="fas fa-search" />
    </el-col>
</el-row>


<el-table :data="files" v-loading="loading" class="file"
    :element-loading-text="$t('common.loadingServerFiles')"
    element-loading-spinner="el-icon-loading"
    element-loading-background="rgba(255, 255, 255, 0.8)"
    style="width: 100%">

    <el-table-column type="expand">
        <template slot-scope="scope">
            <el-button size="mini" icon="fa fa-search" @click="find(scope.row)"> {{ $t('processing.find') }} </el-button>
            <el-button size="mini" icon="fa fa-info" @click="info(scope.row)" :disabled="!scope.row.task"> {{ $t('common.info') }} </el-button>
            <el-divider direction="vertical" />
            <el-button size="mini" icon="fa fa-trash" @click="remove(scope.row)" :disabled="!scope.row.task"> {{ $t('processing.remove') }} </el-button>
            <el-button size="mini" icon="fa fa-stop" @click="stop(scope.row)" :disabled="!scope.row.task"> {{ $t('processing.stop') }} </el-button>
            <el-button size="mini" icon="fa fa-pause" @click="pause(scope.row)" :disabled="!scope.row.task"> {{ $t('processing.pause') }} </el-button>
            <el-button size="mini" icon="fa fa-play" @click="resume(scope.row)" :disabled="!scope.row.task"> {{ $t('processing.resume') }} </el-button>
            <el-button size="mini" icon="fa fa-play" @click="start(scope.row)"> {{ $t('processing.start') }} </el-button>
            <el-divider direction="vertical" />
            <el-button size="mini" icon="fa fa-eye" @click="toggleFileObject(scope.row)" v-if="false"> {{ $t('processing.fileObject') }} </el-button>
            <el-button size="mini" icon="fa fa-eye" @click="toggleFileLogs(scope.row)" v-if="false"> {{ $t('processing.fileLogs') }} </el-button>

            <div style='height: 10px' />

            <el-tag size="small"> {{ $t('processing.percent') }}: {{ scope.row.percentage }}  </el-tag>
            <el-tag size="small" :type="$helper.getFileStatus(scope.row.status)"> {{ $t('common.status') }}: {{ scope.row.status }} </el-tag>
            <el-tag size="small"> {{ $t('common.type') }}: {{ scope.row.type }} </el-tag>
            <el-tag size="small" type="info" v-if="scope.row.cusa"> {{ scope.row.cusa }} </el-tag>
            <el-tag size="small" :type="$helper.getFileSizeType(scope.row.size)"> {{ scope.row.size }} </el-tag>
            <el-tag size="small" type="info"> {{ $t('processing.task') }}: {{ scope.row.task ? scope.row.task : '-' }} </el-tag>
            <el-tag size="small" type="info"> {{ $t('processing.logs') }}: {{ scope.row.logs.length }} </el-tag>

            <el-divider direction="vertical" v-if="false" />
            <el-tag size="small" type="info" v-if="false"> {{ $t('processing.showFileObject') }} </el-tag>
            <el-tag size="small" type="info" v-if="false"> {{ $t('processing.showFileLogs') }} </el-tag>

            <div style='height: 10px' />

            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.fileName') }}: {{ scope.row.name }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.patchedName') }}: {{ scope.row.patchedFilename }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('common.path') }}: {{ scope.row.path }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.pkgUrl') }}: {{ scope.row.url }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.icon0Url') }}: {{ scope.row.image }} </el-tag> <br>


            <pre v-if="showDebugInRow">{{ scope.row }}</pre>
        </template>
    </el-table-column>

    <el-table-column :label="$t('common.cover')" width="100" v-if="sfoEnabled">
        <template slot-scope="scope">
            <div class='image' :style="{ backgroundImage: 'url('+scope.row.image+')' }" />
        </template>
    </el-table-column>        

    <el-table-column prop="name" :label="$t('common.name')">
        <template slot-scope="scope">
            {{ scope.row.name }} <small v-if="scope.row.sfo && scope.row.sfo.readSFOHeader">(v{{ scope.row.sfo.APP_VER}})</small>
            <el-tag size="small" :type="$helper.getAppStoreType(scope.row.sfo.CATEGORY)" style="margin-left: 10px; margin-bottom: 3px;" v-if="scope.row.sfo && scope.row.sfo.readSFOHeader">{{ scope.row.sfo.CATEGORY }}</el-tag>
            
            <div v-if="scope.row.sfo && scope.row.sfo.readSFOHeader">                
                <el-tag size="small" type="info"> {{ scope.row.sfo.CONTENT_ID}} </el-tag>
            </div>
        </template>
    </el-table-column>

    <el-table-column :label="$t('processing.ext')" width="100" v-if="showExtension">
        <template slot-scope="scope">
            <el-tag size="mini"
                    :type="scope.row.ext === '.pkg' ? 'primary' : 'success'"
                    disable-transitions>{{scope.row.ext}}</el-tag>
        </template>
    </el-table-column>

    <el-table-column prop="task" :label="$t('processing.task')" width="105" v-if="showTask && !isPS5"></el-table-column>
    <el-table-column prop="cusa" :label="$t('processing.cusa')" width="100" v-if="showCUSA"></el-table-column>
    <el-table-column prop="cusa" :label="$t('processing.version')" width="100" v-if="showVersion"></el-table-column>

    <el-table-column prop="rest" :label="$t('processing.rest')" width="150" align="center" v-if="!isPS5">
        <template slot-scope="scope">
            <el-tag size="small" plain v-if="scope.row.rest && scope.row.rest != 0"> {{ $helper.secondsToString(scope.row.rest) }} </el-tag>
        </template>
    </el-table-column>

    <el-table-column prop="status" :label="$t('common.status')" width="120" align="center">
        <template slot-scope="scope">
            <el-tag size="small" plain :type="$helper.getFileStatus(scope.row.status)"> <i class="el-icon-loading" v-if="scope.row.status == 'installing'" /> {{ scope.row.status }} </el-tag>
        </template>
    </el-table-column>

    <el-table-column prop="size" :label="$t('common.size')" width="120" align="right">
        <template slot-scope="scope">
            <el-tag size="small" plain :type="$helper.getFileSizeType(scope.row.size)">{{ scope.row.size }}</el-tag>
        </template>
    </el-table-column>

    <el-table-column :label="$t('common.progress')" width="100px" v-if="showPercentage && !isPS5">
        <template slot-scope="scope">
            <el-progress :stroke-width="25" :percentage="scope.row.percentage" :text-inside="true" stroke-linecap="square"></el-progress>
        </template>
    </el-table-column>

    <el-table-column :label="$t('common.operation')" width="150" align="right">
        <template slot-scope="scope">
            <el-button circle size="small" icon="fa fa-minus" @click="removeFromQueue(scope.row)" />

            <el-button circle size="small" icon="fa fa-info" @click="info(scope.row)" v-if="false"> </el-button>
            <el-button circle size="small" icon="fa fa-stop" @click="stop(scope.row)" v-if="false"> </el-button>
            <el-button circle size="small" icon="fa fa-play" v-if="scope.row.status != 'installing'" @click="start(scope.row)"> </el-button>
            <el-button circle size="small" icon="fa fa-pause" v-if="scope.row.status == 'installing'" @click="pause(scope.row)"> </el-button>

            <el-button circle size="small" icon="fab fa-playstation" @click="isInstalled(scope.row)" />

            <el-button circle size="small" icon="fa fa-check" v-if="scope.row.status == 'finished' && scope.row.status == 'serving' && scope.row.status == 'installing'" />
        </template>
    </el-table-column>
</el-table>

<AddFileByURLDialog ref="AddFileByURLDialog"/>
<mainComponents v-if="false" />

<pre v-if="debug">{{ queue }}</pre>
</div>
</template>

<script>
import { get, sync } from 'vuex-pathify'
import JSON5 from 'json5'
import { pushCapped, DEFAULT_LOG_LIMIT } from '../../shared/log-ring.js'

export default {
    name: 'Index',

    data(){ return {
        debug: false,

        loading: false,
        showTask: true,
        showCUSA: false,
        showVersion: false,
        showPercentage: true,
        showExtension: false,
        showDebugInRow: false,
        ints: {},
        search: '',
    }},

    mounted(){
        this.search = ''
    },

    computed: {
        app: get('app'),
        server: get('app/server'),
        queue: get('queue'),
        logs: get('queue/logs'),
        tasks: get('queue/tasks'),
        draggedServingFiles: sync('server/draggedServingFiles'),
        servingFiles: sync('server/servingFiles'),
        queueFiles: get('queue/queue'),
        installedFiles: sync('queue/installed'),
        ps4ip: get('app/getPS4IP'),
        updateInterval: get('app/ps4.update'),
        queueScanner: get('app/server.enableQueueScanner'),
        notify: get('app/config.enableSystemNotifications'),
        isPS5: get('app/isPS5'),
        sfoEnabled: get('app/getReadSFOHeader'),
        getPS4TargetApp: get('app/getPS4TargetApp'),
        files(){ 
            let search = this.search.toLowerCase()

            if(search.length != 0)
                return this.queueFiles.filter( file =>
                    file.name.toLowerCase().includes(search) || 
                    file.cusa.toLowerCase().includes(search) ||
                    file.status.toLowerCase().includes(search)
                )

            return this.queueFiles
        },
        finishedFiles(){
            return this.queueFiles.filter( file => ['finish', 'Sent to PS5'].includes(file.status) )
        }
    },

    methods: {
        checkHB(){
            this.$ps4.checkServer().then( ({ data }) => {
                this.$message({ message: data.message, type: 'success' })
            })
            .catch( e => {
                this.$message({ message: this.$t('processing.noHeartbeat'), type: 'error' })
            })
        },

        async checkPS4(){
                // ps5 check
                if( this.isPS5 )
                    return await this.$ps5.checkPS5()
                        .then( () => {
                            this.log("PS5 Connection available")
                            this.$message({ message: this.$t('processing.ps5ConnectionAvailable'), type: 'success' })
                        })
                        .catch( e => {
                            console.log(e)
                            this.log(e)
                            this.$message({ message: this.$t('processing.ps5ConnectionFailed'), type: 'error' })
                        })
                

                // backwardscompatibility for ps4
                this.$ps4.checkPS4()
                    .then( (res) => {
                        this.log("PS4 is accessible", { status: res.status, statusText: res.statusText })
                        this.$message({ message: this.$t('processing.ps4Accessible'), type: 'success' })
                    })
                    .catch( e => {
                        this.log("Check Playstation: PS4 is not accessible", e)
                        this.$message({ message: this.$t('processing.ps4NotAccessible'), type: 'error' })
                    })
        },

        test(){
            if(this.notify)
                this.sendNotification({ title: this.$t('processing.testNotificationTitle'), body: this.$t('processing.testNotificationBody') })
        },

        isInstalled(file){
            if( this.isPS5 )
                return this.$message({ message: this.$t('processing.isInstalledNotImplemented'), type: "info" })

            this.$ps4.isInstalled(file)
                    .then( ({ data }) => {
                        if(data.exists == true)
                            file.status = 'installed'

                        let { exists, size, type } = data
                        this.log(data.message, { exists, size, type })
                        this.$message({ message: data.message, type: data.type })
                    })
                    .catch( e => {
                        this.clearInterval(file)
                        console.log(e)
                    })
        },

        async start(file){
            // ps5 version 
            if( this.isPS5 ){            
                this.log(file.name + ' install request')                

                return await this.$ps5.install(file)
                    .then( (data) => {
                        // this.$message({ message: file.name + ' send to PS5', file, type: "info" })                        
                        console.log(data)
                        this.log(data)

                        // validate install response 
                        if( data && data.res ){
                            // set the state here 
                            this.setStatus(file, "Sent to PS5")         
                            let code = parseInt(data.res)                        

                            // success
                            if( code == 0 ){
                                this.log(file.name + ' install request successfull', file.url)
                                return this.$message({ 
                                    dangerouslyUseHTMLString: true,
                                    message: this.$t('processing.installRequestSuccess', { name: file.name }),
                                    type: "success" 
                                })
                            }

                            if( code == -2135809020 ){
                                this.log(file.name + ' file at URL not found', file.url)
                                return this.$message({ 
                                    dangerouslyUseHTMLString: true,
                                    message: this.$t('processing.errorPkgNotFound', { code: code, name: file.name }),
                                    type: "error" 
                                })                    
                            }        
                            
                            // something else, maybe in queue, maybe full storage, maybe whatever
                            this.$message({ 
                                dangerouslyUseHTMLString: true,
                                message: this.$t('processing.responseCode', { code: data.res, name: file.name }),
                                type: "info" 
                            })
                        }
                        else {
                            this.$message({ message: this.$t('processing.unknownResponse'), type: "warning" })
                        }
                    })
                    .catch( e => {
                        console.log(e)
                        this.log(e)
                        this.$message({ message: e, type: 'error' })
                    })            
            }          

            // ps4 simple goldhen
            if( this.getPS4TargetApp == 'goldhen' ){
                console.log("GoldHEN Install request")
                return this.$ps4_goldhen.install(file)
                    .then( data => {
                        console.log("GodlHEN Request Done. Check response")
                        console.log(data)
                        this.log(data)
                    })
                    .catch( e => {
                        console.error("GoldHEN Error")
                        console.log(e)
                    })
            }

            // ps4 version
            if(file.task && ['pause', 'stop'].includes(file.status) ){
                console.log(file.name + ' found task id ' + file.task)
                return this.resume(file)
            }

            this.log(file.name + ' prepare start installing', file)

            this.clearInterval(file)

            this.log("Install Request", { type : 'direct', packages: [file.url] })

            await this.$ps4.install(file)
                .then( ({ data }) => {
                    this.log(file.name + ' install', data)

                    // let example =   {
                    //   "status": "success",
                    //   "task_id": 268435806,
                    //   "title": "Tin & Kuna"
                    // }

                    if( data.status == 'success'){
                        this.$store.dispatch('queue/addTask', data)

                        this.setTask(file, data.task_id)
                        this.setStatus(file, 'installing')
                        this.sendNotification({ title: this.$t('processing.installingTitle'), body: this.$t('processing.installingBody', { name: file.name }) })
                        this.startInterval(file)
                        this.$root.track({ name: 'install.success', data: { name: 'Install Request success', value: file.name } })

                        this.log(file.name + ' has been started installing with Task ID ' + data.task_id, data)
                    }
                    else {
                        console.log(file.name + " error on install", data)
                        this.log(file.name + " error on install", data)
                        this.$root.track({ name: 'install.error', data: { name: 'Install Request failed', value: file.name } })
                        // 2157510677 error on double install?
                        // 2157510663 already installed?
                        // 2157510681 task doesn't exist
                    }

                })
                .catch( e => {
                    this.clearInterval(file)
                    console.log(e)
                    this.log("Install error", e, 'error')

                    if(e.status == 'fail' && e.error_code)
                        this.handleStartInstallError(file, e)
                })
        },

        stop(file){
            console.log(file.name + ' stop')

            this.clearInterval(file)

            this.$ps4.stop(file)
                    .then( ({ data }) => {
                        console.log("Stop ", data)
                        this.setStatus(file, 'stop')
                        this.log(file.name + ' stop Task ID ' + file.task, data)
                    })
                    .catch( e => {
                        this.clearInterval(file)
                        console.log(e)
                    })
        },

        pause(file){
            console.log(file.name + ' pause')

            this.clearInterval(file)

            this.$ps4.stop(file)
                    .then( ({ data }) => {
                        console.log("pause ", data)
                        this.setStatus(file, 'pause')
                        this.log(file.name + ' pause', data)
                    })
                    .catch( e => {
                        this.clearInterval(file)
                        console.log(e)
                    })
        },

        resume(file){
            console.log(file.name + ' continue task id ' + file.task)

            this.clearInterval(file)

            this.$ps4.resume(file)
                    .then( ({ data }) => {
                        if(data.status == 'success'){
                            console.log("resume ", data)
                            this.setStatus(file, 'installing')
                            this.startInterval(file)

                            this.log(file.name + ' resume Task ID ' + file.task, data)
                        }
                    })
                    .catch( e => {
                        this.clearInterval(file)
                        console.log(e)
                    })
        },

        remove(file){
            console.log(file.name + ' remove ')

            this.clearInterval(file)

            this.$ps4.remove(file)
                    .then( ({ data }) => {
                        console.log(data)
                        this.log(file.name + ' remove', data)
                    })
                    .catch( e => {
                        this.clearInterval(file)
                        console.log(e)
                    })
        },

        info(file){
            this.$ps4.getTask(file)
                .then( ({ data }) => {
                    // let example = {
                    //   "status": "success",
                    //   "bits": 394,
                    //   "error": 0,
                    //   "length": 2667446272,
                    //   "transferred": 236060672,
                    //   "length_total": 2667446272,
                    //   "transferred_total": 236060672,
                    //   "num_index": 1,
                    //   "num_total": 1,
                    //   "rest_sec": 1116,
                    //   "rest_sec_total": 1116,
                    //   "preparing_percent": 100,
                    //   "local_copy_percent": 0
                    // }                                        
                    
                    if(data.status && data.status == 'success'){
                        let length = Math.round(parseInt(data.length))
                        let done   = Math.round(parseInt(data.transferred))
                        let onePercent = 100 / length
                        let percent = Math.round(done * onePercent)
                        // console.log("percent", length, done, onePercent, percent)
                        let isWorking = data.length != data.transferred
                        let haveRestTime = data.rest_sec_total != 0

                        // check if we are in prepare state
                        if(data.preparing_percent != 100 && data.local_copy_percent != 100 && data.transferred == 0 && data.length == 0){
                            this.log(file.name + ' ps4 is still preparing ' + data.preparing_percent + '%', data)
                            return
                        }

                        if(data.length == 0 && data.transferred == 0){
                            this.log(file.name + ' ps4 prepared but still doing some work', data)
                            return
                        }

                        if(isWorking && percent < 100 && haveRestTime){
                            file.percentage = percent
                            file.rest = data.rest_sec_total
                            this.log(file.name + ' info', data)
                        }
                        else {
                            this.clearInterval(file)
                            file.percentage = 100
                            file.rest = 0
                            this.setStatus(file, 'finish')
                            this.fileInstalled(file, 'installed')

                            this.log(file.name + ' finished', data)
                        }

                        // Cap the per-file log and keep the big poll payload out of
                        // Vue's reactivity system (frozen objects are not observed).
                        pushCapped(file.logs, Object.freeze(data), DEFAULT_LOG_LIMIT)
                    }
                    else {
                        console.log("Task Info Fail", data)
                        this.log(file.name + ' Info fail', data)
                        this.clearInterval(file)
                    }

                })
                .catch( e => {
                    this.clearInterval(file)
                    console.log(e)
                })

            // this.log(file.name + ' info')
        },

        find(file){
            if( this.isPS5 ){
                this.$message({ message: this.$t('processing.findNotImplemented'), type: "info" })
                return
            }

            this.$ps4.find(file)
                    .then( ({ data }) => {
                        this.log(file.name + ' find', data)
                    })
                    .catch( e => {
                        this.clearInterval(file)
                        console.log(e)
                    })
        },

        startInterval(file){
            this.clearInterval(file)
            this.ints[this.intervalKey(file)] = setInterval( () => {
                // console.log(file.name + ' ' + file.percentage)
                this.info(file)
            }, this.updateInterval)
        },

        haveInterval(file){
            if(this.ints[this.intervalKey(file)])
                return this.ints[this.intervalKey(file)]

            return false
        },

        intervalKey(file){
            // patchedFilename is not unique across subdirectories/dragged files
            return file.path || file.patchedFilename
        },

        clearInterval(file){
            const key = this.intervalKey(file)
            const id = this.ints[key]
            if( id ){
                clearInterval(id)
                delete this.ints[key]
            }
        },

        setStatus(file, status){
            this.$store.dispatch('queue/status', { file, status })
        },

        setTask(file, id){
            this.$store.dispatch('queue/task', { file, id })
        },

        log(msg='', data={}, type='log'){
            // this.$store.dispatch('queue/addLog', a)
            this.$root.sendPS4({ time: Date.now(), msg, data, type })
        },

        sendNotification(data){
            if(this.notify)
                this.$root.notify(data)
        },

        fileInstalled(file, status='installed'){
            let servingFile = this.$store.getters['server/findFile'](file)
            if(servingFile){
                servingFile.status = status
            }

            this.setTask(file, '')
            this.sendNotification({ title: this.$t('processing.finishedTitle'), body: this.$t('processing.finishedBody', { name: file.name }) })
            this.$store.dispatch('queue/installed', file)
            this.$root.track({ name: 'installed', data: { name: 'File installed', value: file.name } })


            // queue scanner hook
            if(this.queueScanner)
                this.handleQueueScannerNextItem()
        },

        getRandomInt(max) {
            return Math.floor(Math.random() * max);
        },

        resetAll(){
            this.$confirm(this.$t('processing.resetConfirmMessage'), this.$t('processing.resetConfirmTitle'),
                    {
                    confirmButtonText: this.$t('common.ok'),
                    cancelButtonText: this.$t('common.cancel'),
                    type: 'warning',
                    center: true,
                    })
                    .then(() => {
                        Object.values(this.ints).forEach( i => clearInterval(i) )
                        this.ints = {}
                        this.servingFiles.map( file => file.status = 'serving')
                        this.draggedServingFiles.map( file => file.status = 'serving')

                        this.$store.dispatch('queue/resetAll')
                        this.$root.track({ name: 'resetAll', data: { name: 'Processing Center reset' } })

                        this.$message({
                        type: 'success',
                        message: this.$t('processing.resetDone')
                        });
                    })
                    .catch(() => {
                        // this.$message({
                        //   type: 'info',
                        //   message: 'Reset action canceled'
                        // });
                    });
        },

        resetInstalled(){
            console.log(this.servingFiles)

            this.queueFiles
                    .filter( file => ['installed', 'Sent to PS5'].includes(file.status))
                    .map( file => file.status = 'in queue')

            this.servingFiles
                    .filter( file => ['installed', 'Sent to PS5'].includes(file.status))
                    .map( file => file.status = 'serving')

            this.draggedServingFiles
                    .filter( file => ['installed', 'Sent to PS5'].includes(file.status))
                    .map( file => file.status = 'serving')

            this.$store.dispatch('queue/setInstalled', [])
            this.$root.track({ name: 'resetInstalled', data: { name: 'Reset installed Files' } })
        },

        clearFinishedFiles(){
            this.finishedFiles.map( file => this.removeFromQueue(file))
            this.$root.track({ name: 'clearFinishedFiles', data: { name: 'Clear finished Files' } })
        },

        removeFromQueue(file){
                this.clearInterval(file)
                let servingFile = this.$store.getters['server/findFile'](file)                 

                if(servingFile && servingFile.status == 'in queue'){
                    servingFile.status = 'serving'
                }

                if(file.task){
                    this.stop(file)
                }

                this.$store.dispatch('queue/removeFromQueue', file)
                this.$root.track({ name: 'removeFromQueue', data: { name: 'Removed from Queue', value: file.name } })
        },

        openAddFileDialog(){
            this.$refs.AddFileByURLDialog.show = true
        },

        handleDropdownCommand(cmd){
            this[cmd]()
        },

        toggleQueueScanner(){
            this.$store.dispatch('app/toggleQueueScanner')
            this.$root.track({ name: 'QueueScanner.toggle', data: { name: 'Toggle QueueScanner', value: this.queueScanner } })
        },

        async handleQueueScannerNextItem(){
            let findNextFile = this.queueFiles.filter( f => f.status == 'in queue')
            console.log(findNextFile, findNextFile.length)

            // no items
            if(findNextFile.length == 0)
                return this.$message({
                    type: 'success',
                    message: this.$t('processing.noQueueItems')
                });          

            // handle ps5 bulk action
            if( this.isPS5 )
                return await this.handleQueueScannerNextItemPS5(findNextFile)

            // we have a file in the queue
            if(findNextFile.length > 0){
                let file = findNextFile[0]
                this.$message({
                    dangerouslyUseHTMLString: true,
                    type: 'success',
                    message: this.$t('processing.foundNextFile', { name: file.name }),
                });
                this.$root.track({ name: 'QueueScanner.next', data: { name: 'QueueScanner handle next item in List', value: file.name } })
                await this.start(file)
            }
        },

        async handleQueueScannerNextItemPS5(files=[]){
            this.$confirm(
                this.$t('processing.bulkConfirmMessage', { count: files.length }),
                this.$t('processing.bulkConfirmTitle'),
            {
                dangerouslyUseHTMLString: true,
                confirmButtonText: this.$t('processing.okContinue'),
                cancelButtonText: this.$t('common.cancel'),
                type: 'warning',
                center: true,
            })
            .then( async () => {
                // first check the connection 
                await this.$ps5.checkPS5()
                    .then( async () => {
                        this.log("PS5 Connection is ready for Bulk Requests")
                        this.$message({ message: this.$t('processing.bulkConnectionReady'), type: 'success' })
                        await new Promise( (resolve => setTimeout( () => resolve(), 200)) )
                    })
                    .catch( e => {
                        console.log(e)
                        this.log(e)
                        this.$message({ message: this.$t('processing.bulkConnectionFailed'), type: 'error' })
                        throw new Error('PS5 Connection failed')
                    })

                // warn the user 
                this.$message({
                    dangerouslyUseHTMLString: true,
                    type: 'success',
                    timeout: 3000,
                    message: this.$t('processing.bulkFoundFiles', { count: files.length })
                            // + `for <br>` +  `all files that are 'in queue' from the Queue.`
                })                    

                // countdown 
                await new Promise( (resolve => setTimeout( () => resolve(), 3000)) )

                // bulk request handling 
                let total = files.length 
                for (let i = 0; i < files.length; i++) {
                    await this.start(files[i])
                    await new Promise(resolve => setTimeout(resolve, 2000))
                }

                this.$message({ message: this.$t('processing.bulkFinished'), type: 'success' })

                if( this.notify )
                    this.$root.notify({ title: this.$t('processing.queueScannerNotificationTitle'), body: this.$t('processing.queueScannerNotificationBody', { total: total }) })
            })
            .catch(() => {})
        },

        handleStartInstallError(file, e){
            let code = e.error_code

            if(code==2157510677){
                file.status = 'exists'
                this.handleQueueScannerNextItem()
            }
        },

    }
}
</script>
