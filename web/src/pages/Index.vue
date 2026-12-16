<template>
<div class="ProcessView">

<el-row style="margin-bottom: 20px;">
    <el-col :span="20">
        <el-dropdown @command="handleDropdownCommand" style="margin-right: 10px">
        <el-button size="small" >
            <i class="fa fa-undo" style="margin-right: 5px" /> {{ $t('processing.resetOptions') }} <i class="fa fa-caret-down" style="margin-left: 5px" />
        </el-button>
        <template #dropdown>
        <el-dropdown-menu>
            <el-dropdown-item command="resetAll"> <i class="fa fa-undo" style="margin-right: 5px" /> {{ $t('processing.resetQueueTasksInstalled') }}</el-dropdown-item>
            <el-dropdown-item command="resetInstalled"> <i class="fa fa-undo" style="margin-right: 5px" /> {{ $t('processing.resetInstalled') }}</el-dropdown-item>
            <el-dropdown-item command="clearFinishedFiles"> <i class="fa fa-undo" style="margin-right: 5px" /> {{ $t('processing.removeFinishedFiles') }}</el-dropdown-item>
        </el-dropdown-menu>
        </template>
        </el-dropdown>

        <el-dropdown @command="handleDropdownCommand" style="margin-right: 10px">
        <el-button size="small" >
            <i class="fa fa-check" style="margin-right: 5px" /> {{ $t('processing.checkOptions') }} <i class="fa fa-caret-down" style="margin-left: 5px" />
        </el-button>
        <template #dropdown>
        <el-dropdown-menu>
            <el-dropdown-item command="checkHB"> <i class="fa fa-server" style="margin-right: 5px" /> {{ $t('processing.checkLocalServer') }}</el-dropdown-item>
            <el-dropdown-item command="checkPS4"> <i class="fab fa-playstation" style="margin-right: 5px" /> {{ $t('processing.checkPlaystation') }}</el-dropdown-item>
        </el-dropdown-menu>
        </template>
        </el-dropdown>

        <el-button size="small" @click="openAddFileDialog" v-if="app.config.enableExternalLinks"> <i class="fa fa-link" style="margin-right: 5px" /> {{ $t('processing.addUrl') }} </el-button>

        <el-button size="small" :type="queueScanner ? 'success active' : ' active'" @click="toggleQueueScanner"> <i class="fa fa-sync-alt" style="margin-right: 5px" /> {{ $t('processing.queueScanner') }} </el-button>
        <el-button size="small" @click="handleQueueScannerNextItem" v-if="queueScanner"> <i class="fa fa-play" style="margin-right: 5px" /> {{ $t('processing.autostart') }} </el-button>

        <el-button size="small" @click="test" v-if="false">{{ $t('processing.test') }} </el-button>
    </el-col>
    <el-col :span="4">
        <el-input v-model="search" size="small" :placeholder="$t('common.search')">
            <template #prefix><i class="fas fa-search" /></template>
        </el-input>
    </el-col>
</el-row>


<el-table :data="files" v-loading="loading" class="file"
    :element-loading-text="$t('common.loadingServerFiles')"
    element-loading-background="rgba(255, 255, 255, 0.8)"
    style="width: 100%">

    <el-table-column type="expand">
        <template #default="scope">
            <el-button size="small" @click="find(scope.row)"> <i class="fa fa-search" style="margin-right: 5px" /> {{ $t('processing.find') }} </el-button>
            <el-button size="small" @click="info(scope.row)" :disabled="!scope.row.task"> <i class="fa fa-info" style="margin-right: 5px" /> {{ $t('common.info') }} </el-button>
            <el-divider direction="vertical" />
            <el-button size="small" @click="remove(scope.row)" :disabled="!scope.row.task"> <i class="fa fa-trash" style="margin-right: 5px" /> {{ $t('processing.remove') }} </el-button>
            <el-button size="small" @click="stop(scope.row)" :disabled="!scope.row.task"> <i class="fa fa-stop" style="margin-right: 5px" /> {{ $t('processing.stop') }} </el-button>
            <el-button size="small" @click="pause(scope.row)" :disabled="!scope.row.task"> <i class="fa fa-pause" style="margin-right: 5px" /> {{ $t('processing.pause') }} </el-button>
            <el-button size="small" @click="resume(scope.row)" :disabled="!scope.row.task"> <i class="fa fa-play" style="margin-right: 5px" /> {{ $t('processing.resume') }} </el-button>
            <el-button size="small" @click="start(scope.row)"> <i class="fa fa-play" style="margin-right: 5px" /> {{ $t('processing.start') }} </el-button>
            <el-divider direction="vertical" />
            <el-button size="small" @click="toggleFileObject(scope.row)" v-if="false"> <i class="fa fa-eye" style="margin-right: 5px" /> {{ $t('processing.fileObject') }} </el-button>
            <el-button size="small" @click="toggleFileLogs(scope.row)" v-if="false"> <i class="fa fa-eye" style="margin-right: 5px" /> {{ $t('processing.fileLogs') }} </el-button>

            <div style='height: 10px' />

            <el-tag size="small"> {{ $t('processing.percent') }}: {{ scope.row.percentage }}  </el-tag>
            <el-tag size="small" :type="$helper.getFileStatus(scope.row.status)"> {{ $t('common.status') }}: {{ scope.row.status }} </el-tag>
            <el-tag size="small"> {{ $t('common.type') }}: {{ scope.row.type }} </el-tag>
            <el-tag size="small" type="info" v-if="scope.row.cusa"> {{ scope.row.cusa }} </el-tag>
            <el-tag size="small" :type="$helper.getFileSizeType(scope.row.size)"> {{ scope.row.size }} </el-tag>
            <el-tag size="small" type="info"> {{ $t('processing.task') }}: {{ scope.row.task ? scope.row.task : '-' }} </el-tag>
            <el-tag size="small" type="info"> {{ $t('processing.logs') }}: {{ scope.row.logs.length }} </el-tag>

            <el-divider direction="vertical" v-if="false" />
            <el-tag size="small" type="info" v-if="false"> {{ $t('processing.showFileObject') }} </el-tag>
            <el-tag size="small" type="info" v-if="false"> {{ $t('processing.showFileLogs') }} </el-tag>

            <div style='height: 10px' />

            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.fileName') }}: {{ scope.row.name }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.patchedName') }}: {{ scope.row.patchedFilename }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('common.path') }}: {{ scope.row.path }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.pkgUrl') }}: {{ scope.row.url }} </el-tag> <br>
            <el-tag size="small" type="info" style="margin-bottom: 3px"> {{ $t('processing.icon0Url') }}: {{ scope.row.image }} </el-tag> <br>


            <pre v-if="showDebugInRow">{{ scope.row }}</pre>
        </template>
    </el-table-column>

    <el-table-column :label="$t('common.cover')" width="100" v-if="sfoEnabled">
        <template #default="scope">
            <div class='image' :style="{ backgroundImage: 'url('+scope.row.image+')' }" />
        </template>
    </el-table-column>

    <el-table-column prop="name" :label="$t('common.name')">
        <template #default="scope">
            {{ scope.row.name }} <small v-if="scope.row.sfo && scope.row.sfo.readSFOHeader">(v{{ scope.row.sfo.APP_VER}})</small>
            <el-tag size="small" :type="$helper.getAppStoreType(scope.row.sfo.CATEGORY)" style="margin-left: 10px; margin-bottom: 3px;" v-if="scope.row.sfo && scope.row.sfo.readSFOHeader">{{ scope.row.sfo.CATEGORY }}</el-tag>

            <div v-if="scope.row.sfo && scope.row.sfo.readSFOHeader">
                <el-tag size="small" type="info"> {{ scope.row.sfo.CONTENT_ID}} </el-tag>
            </div>
        </template>
    </el-table-column>

    <el-table-column :label="$t('processing.ext')" width="100" v-if="showExtension">
        <template #default="scope">
            <el-tag size="small"
                    :type="scope.row.ext === '.pkg' ? 'primary' : 'success'"
                    disable-transitions>{{scope.row.ext}}</el-tag>
        </template>
    </el-table-column>

    <el-table-column prop="task" :label="$t('processing.task')" width="105" v-if="showTask && !isPS5"></el-table-column>
    <el-table-column prop="cusa" :label="$t('processing.cusa')" width="100" v-if="showCUSA"></el-table-column>
    <el-table-column prop="cusa" :label="$t('processing.version')" width="100" v-if="showVersion"></el-table-column>

    <el-table-column prop="rest" :label="$t('processing.rest')" width="150" align="center" v-if="!isPS5">
        <template #default="scope">
            <el-tag size="small" plain v-if="scope.row.rest && scope.row.rest != 0"> {{ $helper.secondsToString(scope.row.rest) }} </el-tag>
        </template>
    </el-table-column>

    <el-table-column prop="status" :label="$t('common.status')" width="120" align="center">
        <template #default="scope">
            <el-tag size="small" plain :type="$helper.getFileStatus(scope.row.status)"> <i class="fa fa-spinner fa-spin" v-if="scope.row.status == 'installing'" /> {{ scope.row.status }} </el-tag>
        </template>
    </el-table-column>

    <el-table-column prop="size" :label="$t('common.size')" width="120" align="right">
        <template #default="scope">
            <el-tag size="small" plain :type="$helper.getFileSizeType(scope.row.size)">{{ scope.row.size }}</el-tag>
        </template>
    </el-table-column>

    <el-table-column :label="$t('common.progress')" width="100px" v-if="showPercentage && !isPS5">
        <template #default="scope">
            <el-progress :stroke-width="25" :percentage="scope.row.percentage" :text-inside="true" stroke-linecap="square"></el-progress>
        </template>
    </el-table-column>

    <el-table-column :label="$t('common.operation')" width="150" align="right">
        <template #default="scope">
            <el-button circle size="small" @click="removeFromQueue(scope.row)"> <i class="fa fa-minus" /> </el-button>

            <el-button circle size="small" @click="info(scope.row)" v-if="false"> <i class="fa fa-info" /> </el-button>
            <el-button circle size="small" @click="stop(scope.row)" v-if="false"> <i class="fa fa-stop" /> </el-button>
            <el-button circle size="small" v-if="scope.row.status != 'installing'" @click="start(scope.row)"> <i class="fa fa-play" /> </el-button>
            <el-button circle size="small" v-if="scope.row.status == 'installing'" @click="pause(scope.row)"> <i class="fa fa-pause" /> </el-button>

            <el-button circle size="small" @click="isInstalled(scope.row)"> <i class="fab fa-playstation" /> </el-button>

            <el-button circle size="small" v-if="scope.row.status == 'finished' && scope.row.status == 'serving' && scope.row.status == 'installing'"> <i class="fa fa-check" /> </el-button>
        </template>
    </el-table-column>
</el-table>

<AddFileByURLDialog ref="AddFileByURLDialog"/>
<mainComponents v-if="false" />

<pre v-if="debug">{{ queue }}</pre>
</div>
</template>

<script>
import AddFileByURLDialog from '@/components/AddFileByURLDialog.vue'
import mainComponents from '@/components/main.vue'
import { useAppStore, useQueueStore, useServerStore } from '@/store'

export default {
    name: 'Index',

    components: {
        AddFileByURLDialog,
        mainComponents,
    },

    data(){ return {
        debug: false,

        loading: false,
        showTask: true,
        showCUSA: false,
        showVersion: false,
        showPercentage: true,
        showExtension: false,
        showDebugInRow: false,
        search: '',
    }},

    mounted(){
        this.search = ''
    },

    computed: {
        appStore(){ return useAppStore() },
        serverStore(){ return useServerStore() },
        queueStore(){ return useQueueStore() },

        app(){ return this.appStore },
        server(){ return this.appStore.server },
        queue(){ return this.queueStore.$state },
        logs(){ return this.queueStore.logs },
        tasks(){ return this.queueStore.tasks },
        draggedServingFiles(){ return this.serverStore.draggedServingFiles },
        servingFiles(){ return this.serverStore.servingFiles },
        queueFiles(){ return this.queueStore.queue },
        installedFiles(){ return this.queueStore.installed },
        ps4ip(){ return this.appStore.getPS4IP },
        updateInterval(){ return this.appStore.ps4.update },
        queueScanner(){ return this.appStore.server.enableQueueScanner },
        notify(){ return this.appStore.config.enableSystemNotifications },
        isPS5(){ return this.appStore.isPS5 },
        sfoEnabled(){ return this.appStore.getReadSFOHeader },
        getPS4TargetApp(){ return this.appStore.getPS4TargetApp },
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
                this.$message({ message: data.message, type: 'success' })
            })
            .catch( e => {
                this.$message({ message: this.$t('processing.noHeartbeat'), type: 'error' })
            })
        },

        async checkPS4(){
            // ps5 check
            if( this.isPS5 ){
                try {
                    await this.$ps5.checkPS5()
                    this.log("PS5 Connection available")
                    this.$message({ message: this.$t('processing.ps5ConnectionAvailable'), type: 'success' })
                }
                catch(e){
                    console.log(e)
                    this.log(e)
                    this.$message({ message: this.$t('processing.ps5ConnectionFailed'), type: 'error' })
                }
                return
            }

            if( this.getPS4TargetApp == 'goldhen' ){
                try {
                    await this.$ps4_goldhen.checkPS4()
                    this.log("PS4 is accessible")
                    this.$message({ message: this.$t('processing.ps4Accessible'), type: 'success' })
                }
                catch(e){
                    console.log(e)
                    this.log("Check Playstation: PS4 is not accessible", e)
                    this.$message({ message: this.$t('processing.ps4NotAccessible'), type: 'error' })
                }
                return
            }

            // backwardscompatibility for ps4
            this.$ps4.checkPS4()
                .then( (res) => {
                    this.log("PS4 is accessible", { status: res.status, statusText: res.statusText })
                    this.$message({ message: this.$t('processing.ps4Accessible'), type: 'success' })
                })
                .catch( e => {
                    this.log("Check Playstation: PS4 is not accessible", e)
                    this.$message({ message: this.$t('processing.ps4NotAccessible'), type: 'error' })
                })
        },

        test(){
            if(this.notify)
                this.sendNotification({ title: this.$t('processing.testNotificationTitle'), body: this.$t('processing.testNotificationBody') })
        },

        async isInstalled(file){
            if( this.isPS5 )
                return this.$message({ message: this.$t('processing.isInstalledNotImplemented'), type: "info" })

            try {
                const res = await this.queueStore.checkInstalled(file)
                const data = res && res.data ? res.data : (res || {})
                const exists = data.exists === true || data.exists === 'true'
                const size = data.size || ''
                const type = data.type || (exists ? 'warning' : 'success')
                const message = data.message || (exists ? file.name + ' exists already on your PS4' : file.name + ' can be installed.')

                if(exists)
                    file.status = 'installed'

                this.log(message, { exists, size, type })
                this.$message({ message, type })
            }
            catch(e){
                console.log(e)
                this.log(String(e && e.message ? e.message : e), {}, 'error')
                this.$message({ message: String((e && e.message) || e), type: 'error' })
            }
        },

        async start(file){
            this.log(file.name + ' start request', file)

            try {
                const data = await this.queueStore.start(file)
                if( this.isPS5 ){
                    if( data && typeof data === 'object' && data.res !== undefined ){
                        const code = parseInt(data.res)
                        if( code == 0 ){
                            this.log(file.name + ' install request successfull', data)
                            this.$message({
                                dangerouslyUseHTMLString: true,
                                message: this.$t('processing.installRequestSuccess', { name: file.name }),
                                type: 'success',
                            })
                        }
                        else if( code == -2135809020 ){
                            this.log(file.name + ' file at URL not found', data)
                            this.$message({
                                dangerouslyUseHTMLString: true,
                                message: this.$t('processing.errorPkgNotFound', { code: code, name: file.name }),
                                type: 'error',
                            })
                        }
                        else {
                            this.$message({
                                dangerouslyUseHTMLString: true,
                                message: this.$t('processing.responseCode', { code: data.res, name: file.name }),
                                type: 'info',
                            })
                        }
                    }
                    else {
                        this.$message({ message: this.$t('processing.unknownResponse'), type: 'warning' })
                    }
                }
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
                this.$message({ message: String((e && e.message) || e), type: 'error' })
            }
        },

        async stop(file){
            console.log(file.name + ' stop')

            try {
                await this.queueStore.stop(file)
                this.log(file.name + ' stop Task ID ' + file.task, file)
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
            }
        },

        async pause(file){
            console.log(file.name + ' pause')

            try {
                await this.queueStore.pause(file)
                this.log(file.name + ' pause', file)
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
            }
        },

        async resume(file){
            console.log(file.name + ' continue task id ' + file.task)

            try {
                await this.queueStore.resume(file)
                this.log(file.name + ' resume Task ID ' + file.task, file)
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
            }
        },

        async remove(file){
            console.log(file.name + ' remove ')

            try {
                await this.queueStore.unregister(file)
                this.log(file.name + ' remove', file)
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
            }
        },

        async info(file){
            if( !file.task )
                return

            try {
                const data = await this.queueStore.fetchTaskInfo(file)
                this.log(file.name + ' info', data)
            }
            catch(e){
                console.log(e)
                this.log(file.name + ' Info fail', e)
            }
        },

        async find(file){
            if( this.isPS5 ){
                this.$message({ message: this.$t('processing.findNotImplemented'), type: "info" })
                return
            }

            try {
                const data = await this.queueStore.findTask(file)
                this.log(file.name + ' find', data)
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
            }
        },

        log(msg='', data={}, type='log'){
            if( this.$root && typeof this.$root.log === 'function' )
                this.$root.log(msg, data, type)
        },

        sendNotification(data){
            if(this.notify)
                this.$root.notify(data)
        },

        resetAll(){
            this.$confirm(this.$t('processing.resetConfirmMessage'), this.$t('processing.resetConfirmTitle'),
                    {
                    confirmButtonText: this.$t('common.ok'),
                    cancelButtonText: this.$t('common.cancel'),
                    type: 'warning',
                    center: true,
                    })
                    .then(async () => {
                        await this.queueStore.resetAll()
                        await this.serverStore.updateRoutes()
                        this.$root.track({ name: 'resetAll', data: { name: 'Processing Center reset' } })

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

        async resetInstalled(){
            console.log(this.servingFiles)

            await this.queueStore.resetInstalled()
            await this.serverStore.updateRoutes()
            this.$root.track({ name: 'resetInstalled', data: { name: 'Reset installed Files' } })
        },

        async clearFinishedFiles(){
            await this.queueStore.clearFinished()
            await this.serverStore.updateRoutes()
            this.$root.track({ name: 'clearFinishedFiles', data: { name: 'Clear finished Files' } })
        },

        async removeFromQueue(file){
            let servingFile = this.serverStore.findFile(file)

            if(servingFile && servingFile.status == 'in queue'){
                servingFile.status = 'serving'
            }

            try {
                if(file.task)
                    await this.queueStore.stop(file).catch(() => {})

                await this.queueStore.removeFromQueue(file)
                await this.serverStore.updateRoutes()
            }
            catch(e){
                console.log(e)
                this.log(e, {}, 'error')
            }

            this.$root.track({ name: 'removeFromQueue', data: { name: 'Removed from Queue', value: file.name } })
        },

        openAddFileDialog(){
            this.$refs.AddFileByURLDialog.show = true
        },

        handleDropdownCommand(cmd){
            if( typeof this[cmd] === 'function' )
                this[cmd]()
        },

        toggleQueueScanner(){
            const newVal = !this.appStore.server.enableQueueScanner
            this.appStore.server.enableQueueScanner = newVal
            this.appStore.scheduleSave()
            this.queueStore.setScanner(newVal).catch(e => console.log('setScanner failed', e))
            this.$root.track({ name: 'QueueScanner.toggle', data: { name: 'Toggle QueueScanner', value: newVal } })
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
                this.$root.track({ name: 'QueueScanner.next', data: { name: 'QueueScanner handle next item in List', value: file.name } })

                try {
                    await this.queueStore.scannerNext()
                }
                catch(e){
                    console.log(e)
                    this.log(e, {}, 'error')
                    this.$message({ message: String((e && e.message) || e), type: 'error' })
                }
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
                try {
                    await this.$ps5.checkPS5()
                    this.log("PS5 Connection is ready for Bulk Requests")
                    this.$message({ message: this.$t('processing.bulkConnectionReady'), type: 'success' })
                    await new Promise( (resolve => setTimeout( () => resolve(), 200)) )
                }
                catch(e){
                    console.log(e)
                    this.log(e)
                    this.$message({ message: this.$t('processing.bulkConnectionFailed'), type: 'error' })
                    throw new Error('PS5 Connection failed')
                }

                // warn the user
                this.$message({
                    dangerouslyUseHTMLString: true,
                    type: 'success',
                    timeout: 3000,
                    message: this.$t('processing.bulkFoundFiles', { count: files.length })
                })

                // countdown
                await new Promise( (resolve => setTimeout( () => resolve(), 3000)) )

                // bulk request handling
                try {
                    await this.queueStore.scannerNext()
                }
                catch(e){
                    console.log(e)
                    this.log(e, {}, 'error')
                    this.$message({ message: String((e && e.message) || e), type: 'error' })
                    return
                }

                this.$message({ message: this.$t('processing.bulkFinished'), type: 'success' })

                if( this.notify )
                    this.$root.notify({ title: this.$t('processing.queueScannerNotificationTitle'), body: this.$t('processing.queueScannerNotificationBody', { total: files.length }) })
            })
            .catch(() => {})
        },

    }
}
</script>
