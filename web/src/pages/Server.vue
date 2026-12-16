<template>
<div class="ServerView">

    <el-row style="margin-bottom: 20px">
        <el-button :type="$helper.is(tab == 'server', 'success active', '')" data-umami-event="tab.server" @click="$root.serverTab = 'server'"> {{ $t('serverPage.baseFiles') }} </el-button>
        <el-button :type="$helper.is(tab == 'dragged', 'success active', '')" data-umami-event="tab.dragged"  @click="$root.serverTab = 'dragged'"> {{ $t('serverPage.draggedFiles') }} </el-button>
        <el-button disabled> {{ $t('serverPage.upcomingHostFiles') }} </el-button>
    </el-row>

    <el-row style="margin-bottom: 20px;">
      <el-col :span="20" style="display: flex">
            <el-button @click="reload" size="small" style="margin-right: 10px; height: 32px;" v-if="tab == 'server'"> <i class="fa fa-undo" style="margin-right: 5px" /> {{ $t('serverPage.reload') }} </el-button>

            <el-form class="base_path_input_form" v-if="$root.serverTab == 'server'">
            <el-form-item style="margin: 0px; width: 100%;">
                <el-input size="small" :placeholder="$t('serverConfig.basePathPlaceholder')" v-model="server.base_path" disabled>
                    <template #append>
                      <el-button size="small" @click="enterManuallyBasePath"> <i class="fa fa-pencil-alt" /> </el-button>
                      <el-button size="small" @click="selectBasePath"> <i class="fa fa-folder" /> </el-button>
                      <el-button size="small" @click="addAllFilesToQueue"> <i class="fa fa-plus" style="margin-right: 5px" /> {{ $t('serverPage.addAllToQueue') }} </el-button>
                    </template>
                </el-input>
            </el-form-item>
            </el-form>

            <el-button size="small" @click="removeFilesFromDragged" v-if="tab == 'dragged'"> <i class="fa fa-trash" style="margin-right: 5px" /> {{ $t('serverPage.removeAllFiles') }} </el-button>
            <el-button size="small" @click="addAllFilesToQueue" v-if="tab == 'dragged'"> <i class="fa fa-plus" style="margin-right: 5px" /> {{ $t('serverPage.addAllToQueue') }} </el-button>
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
              <el-tag size="small" type="info" style="margin-bottom: 3px;"> {{ $t('common.path') }}: {{ scope.row.path }} </el-tag> <br>
              <el-tag size="small" type="info" style="margin-bottom: 3px;"> {{ $t('processing.pkgUrl') }}: {{ scope.row.url }} </el-tag> <br>
              <el-tag size="small" type="info" style="margin-bottom: 3px;"> {{ $t('processing.icon0Url') }}: {{ scope.row.image }} </el-tag> <br>
              <el-tag size="small" type="info" style="white-space:pre; height: auto; line-height: 1.1;" v-if="debugItemInRow">{{ scope.row }}</el-tag>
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

        <el-table-column prop="cusa" :label="$t('common.titleId')" width="110" align="center" v-if="showCUSA">
            <template #default="scope">
                <small style="font-size:12px">{{ scope.row.cusa }}</small>
            </template>
        </el-table-column>

        <el-table-column prop="status" :label="$t('common.status')" width="120" align="center">
          <template #default="scope">
              <el-tag size="small" plain :type="$helper.getFileStatus(scope.row.status)">{{ scope.row.status }}</el-tag>
          </template>
        </el-table-column>

        <el-table-column prop="size" :label="$t('common.size')" width="120" align="right">
          <template #default="scope">
              <el-tag size="small" plain :type="$helper.getFileSizeType(scope.row.size)">{{ scope.row.size }}</el-tag>
          </template>
        </el-table-column>

        <el-table-column :label="$t('common.progress')" width="100px" v-if="showPercentage">
            <template #default="scope">
                <el-tag size="small" v-if="0">n/a</el-tag>
                <el-progress :stroke-width="15" :percentage="scope.row.percentage" :text-inside="true" stroke-linecap="square"></el-progress>
            </template>
        </el-table-column>

        <el-table-column :label="$t('common.operation')" width="100" align="right">
            <template #default="scope">
                <el-button circle size="small" @click="removeFromQueue(scope.row)" v-if="scope.row.status == 'in queue'"> <i class="fa fa-minus" /> </el-button>
                <el-button circle size="small" @click="addToQueue(scope.row)" v-if="scope.row.status != 'in queue'"> <i class="fa fa-plus" /> </el-button>
                <el-button circle size="small" @click="check(scope.row.url)" v-if="tab == 'server'"> <i class="fa fa-cloud-download-alt" /> </el-button>
                <el-button circle size="small" @click="removeFileFromDragged(scope.row)" v-if="tab == 'dragged'"> <i class="fa fa-trash" /> </el-button>
            </template>
        </el-table-column>
    </el-table>

    <template class='file_list' v-if="debug">
        <pre>{{ server.base_path }}</pre>
        <pre>{{ files }}</pre>
    </template>

</div>
</template>

<script>
import { api } from '@/api'
import { useAppStore, useQueueStore, useServerStore } from '@/store'

export default {
    name: 'ServerList',

    data(){ return {
        debug: false,
        debugItemInRow: true,

        showExtension: false,
        showCUSA: true,
        showVersion: false,
        showPercentage: false,

        search: '',
    }},

    mounted(){
        this.search = ''
    },

    computed: {
        appStore(){ return useAppStore() },
        queueStore(){ return useQueueStore() },
        serverStore(){ return useServerStore() },
        server(){ return this.appStore.server },
        draggedFiles(){ return this.serverStore.draggedFiles },
        draggedServingFiles(){ return this.serverStore.draggedServingFiles },
        serverFiles(){ return this.serverStore.serverFiles },
        servingFiles(){ return this.serverStore.servingFiles },
        queueFiles(){ return this.queueStore.queue },
        routes(){ return this.serverStore.routes },
        loading(){ return this.serverStore.loading },
        sfoEnabled(){ return this.appStore.getReadSFOHeader },
        files(){
            let search = this.search.toLowerCase()
            let finalFiles = this.servingFiles

            if( this.tab == 'dragged' )
                finalFiles = this.draggedServingFiles

            if(search.length != 0)
              return finalFiles.filter( file =>
                  file.name.toLowerCase().includes(search) ||
                  file.cusa.toLowerCase().includes(search) ||
                  file.status.toLowerCase().includes(search)
                )

            // legacy
            return finalFiles
        },
        tab(){
            return this.$root.serverTab
        },
    },

    methods: {
        reload(){
            if(!this.server.base_path){
                this.$message({
                  type: 'warning',
                  message: this.$t('serverPage.noBasePath')
                });
                return
            }

            console.log("Reload files at base path. Triggered though Server-List")
            this.loadFiles()
        },

        check(url){
            this.$root.openWithAutoclose(url)
        },

        async addToQueue(file){
            let find = this.queueStore.isInQueueUnique(file)

            if(!find){
                file.status = 'in queue'
                await this.queueStore.addToQueue(file)
                await this.serverStore.updateRoutes()
                this.$root.track({ name: 'addToQueue', data: { name: 'Added to Queue', value: file.name } })
            }
            else {
                if(file.status == 'serving')
                  file.status = 'in queue'

                this.$message({
                    message: this.$t('serverPage.alreadyInQueue', { name: file.name }),
                    type: 'warning'
                })
            }
        },

        async removeFromQueue(file, notify=true){
            let servingFile = this.serverStore.findFile(file)

            if(servingFile && servingFile.status == 'in queue'){
                servingFile.status = 'serving'
                await this.queueStore.removeFromQueue(file)
                await this.serverStore.updateRoutes()
                this.$root.track({ name: 'removeFromQueue', data: { name: 'Removed from Queue', value: file.name } })
            }
            else {
                if( notify )
                    this.$message({
                        message: this.$t('serverPage.cannotRemove', { name: file.name }),
                        type: 'warning'
                    })
            }
        },

        async addAllFilesToQueue(){
            for( const file of this.files ){
                if( !this.queueStore.isInQueue(file) )
                    await this.addToQueue(file)
            }

            this.$message({
              type: 'success',
              message: this.$t('serverPage.allAdded')
            });
            this.$root.track({ name: 'addAllFilesToQueue', data: { name: 'Add all files to the Queue' } })
        },

        enterManuallyBasePath(){
            this.$prompt(this.$t('serverPage.inputBasePath'), this.$t('serverPage.basePathForServer'), {
              confirmButtonText: this.$t('common.ok'),
              cancelButtonText: this.$t('common.cancel'),
              // inputPattern: /[\w!#$%&'*+/=?^_`{|}~-]+(?:\.[\w!#$%&'*+/=?^_`{|}~-]+)*@(?:[\w](?:[\w-]*[\w])?\.)+[\w](?:[\w-]*[\w])?/,
              // inputErrorMessage: 'Invalid Email'
            }).then(({ value }) => {
                if(value){
                    this.server.base_path = value
                    this.$message({
                      type: 'success',
                      message: this.$t('serverPage.basePathSet', { path: value })
                    });
                    this.loadFiles()
                }
            }).catch(() => {
                this.$message({
                  type: 'info',
                  message: this.$t('serverPage.inputCanceled')
                });
            });
        },

        async selectBasePath(){
            const selected = await api.selectDirectory()
            let path = null

            if( typeof selected === 'string' )
                path = selected
            else if( selected && !selected.canceled )
                path = selected.filePaths ? selected.filePaths[0] : selected.path

            if( path ){
                this.server.base_path = path
                this.appStore.setServer(this.server)
                this.loadFiles()
            }
        },

        async loadFiles(){
            await this.serverStore.loadFiles(this.server.base_path)

            this.$message({
                type: 'success',
              message: this.$t('serverPage.filesReloaded')
            });
            this.$root.track({ name: 'reload', data: { name: 'Reload Server files from base Path' } })
        },

        async removeFilesFromDragged(){
            let leftFilesWithNoQueue = this.draggedServingFiles.filter( file => file.status != 'serving')
            await this.serverStore.setDraggedFiles(leftFilesWithNoQueue)

            this.$message({
                type: 'success',
              message: this.$t('serverPage.notServingRemoved')
            });
            this.$root.track({ name: 'removeFilesFromDragged', data: { name: 'Remove all dragged Items' } })
        },

        removeFileFromDragged(file){
            let fileInQueue = this.queueStore.isInQueue(file)

            if( fileInQueue ){
                return this.$confirm(
                    `<b>${file.name}</b><br>${this.$t('serverPage.isInQueue')}<br>${this.$t('serverPage.confirmRemoveFile')}`,
                    this.$t('serverPage.removeFileFromList'),
                    {
                        dangerouslyUseHTMLString: true,
                        showCancelButton: true,
                        confirmButtonText: this.$t('common.ok'),
                        cancelButtonText: this.$t('common.cancel'),
                    }
                )
                .then( _ => {
                    this.removeFileFromDraggedHandler(file)
                })
                .catch( _ => {})
            }

            this.removeFileFromDraggedHandler(file)
        },

        async removeFileFromDraggedHandler(file){
            await this.removeFromQueue(file, false)
            let cleaned = this.draggedServingFiles.filter( f => f.path != file.path )
            await this.serverStore.setDraggedFiles(cleaned)
            this.$root.track({ name: 'removeFileFromDraggedHandler', data: { name: 'Remove dragged File from List', value: file.name } })
        }

    }
}
</script>

<style lang="scss" scoped>
.path_input_tag {
  margin-right: 10px;
  max-width: 100%;
  overflow: hidden;
}

.base_path_input_form {
    width: 100%;
    margin-right: 10px;
    margin-bottom: 0px;
}

.base_path_input_form .el-form-item__content {
    line-height: 1;
}
</style>
