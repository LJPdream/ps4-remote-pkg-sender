<template>
<div id='server_config'>

  <el-divider content-position="left">{{ $t('serverConfig.localServerConfiguration') }}</el-divider>

  <div class="q-pl-md">
  <el-form :inline="true" label-width="150px" size="small" label-position="left" @submit.prevent>
      <el-row :gutter="10">
          <el-col :span="10">
              <el-form-item :label="$t('serverConfig.serverIp')">
                  <el-select v-model="server.ip" :placeholder="$t('serverConfig.networkInterface')" default-first-option>
                      <el-option :label="i.title" :value="i.ip" v-for="i in ifaces" :key="i.ip"></el-option>
                  </el-select>
              </el-form-item>
          </el-col>
          <el-col :span="10">
              <el-form-item :label="$t('serverConfig.port')">
                <el-input v-model="server.port"></el-input>
              </el-form-item>
          </el-col>
          <el-col :span="4">
              <el-button size="small" style="width: calc(100% - 40px)" @click="$root.openServer()"> <i class="fa fa-server" style="margin-right: 5px" /> {{ $t('serverConfig.server') }} </el-button>
          </el-col>
      </el-row>

      <el-row :gutter="10">
          <el-col :span="10">
              <el-form-item :label="$t('serverConfig.serverApp')">
                  <el-select v-model="server.app" :placeholder="$t('serverConfig.application')" default-first-option>
                      <el-option :label="i.title" :value="i.app" :disabled="i.disabled" v-for="i in apps" :key="i.app"></el-option>
                  </el-select>
              </el-form-item>
          </el-col>
          <el-col :span="10">
              <el-form-item :label="$t('serverConfig.status')">
                  <el-tag size="small" style="width:100%;" :type="$helper.getServerStatusType(status)">{{ status }}</el-tag>
              </el-form-item>
          </el-col>
          <el-col :span="4">
              <el-button size="small" @click="$root.sendServer('refresh')"> <i class="fa fa-sync-alt" /> </el-button>
              <el-button size="small" @click="toggleServer"> <i class="fa fa-power-off" /> </el-button>
          </el-col>
      </el-row>


      <el-divider content-position="right">{{ $t('serverConfig.location') }}</el-divider>
      <el-row>
          <el-col :span="24">
              <el-form-item :label="$t('serverConfig.pkgBasePath')" class="base_path">
                <el-input :placeholder="$t('serverConfig.basePathPlaceholder')" v-model="server.base_path" disabled>
                    <template #append>
                      <el-button size="small" @click="enterManuallyBasePath"> <i class="fa fa-pencil-alt" style="margin-right: 5px" /> {{ $t('serverConfig.enterManually') }}</el-button>
                      <el-button size="small" @click="selectBasePath"> <i class="fa fa-folder" style="margin-right: 5px" /> {{ $t('serverConfig.choosePath') }}</el-button>
                    </template>
                </el-input>
              </el-form-item>
          </el-col>
      </el-row>

      <div>
          <el-form-item :label="$t('serverConfig.autoScan')">
              <el-checkbox v-model="server.auto_scan_on_startup" disabled>{{ $t('serverConfig.autoScanOnStartup') }}</el-checkbox>
          </el-form-item>
      </div>
      <div>
          <el-form-item :label="$t('serverConfig.deepScan')">
              <el-checkbox v-model="server.scan_subdir">{{ $t('serverConfig.scanSubdir') }}</el-checkbox>
          </el-form-item>
      </div>

      <el-divider content-position="right">{{ $t('serverConfig.features') }}</el-divider>
      <div>
          <el-form-item :label="$t('serverConfig.urlPrefix')">
              <el-checkbox v-model="server.prependFullPath"> {{ $t('serverConfig.urlPrefixNote') }}</el-checkbox>
          </el-form-item>
      </div>
      <div>
          <el-form-item :label="$t('serverConfig.queueScanner')">
              <el-checkbox v-model="server.enableQueueScanner"> {{ $t('serverConfig.queueScannerNote') }}</el-checkbox>
          </el-form-item>
      </div>
      <div>
          <el-form-item :label="$t('serverConfig.readSfoHeader')">
              <el-checkbox v-model="server.readSFOHeader" :disabled="ps4.app == 'goldhen'"> {{ $t('serverConfig.readSfoHeaderNote') }} </el-checkbox>
          </el-form-item>
      </div>

  </el-form>
  </div>

  <template v-if="debug">
    <pre>Server {{ server }}</pre>
    <pre>Interfaces {{ ifaces }}</pre>
  </template>

</div>
</template>

<script>
import { api } from '@/api'
import { useAppStore, useServerStore } from '@/store'

export default {
    name: 'ServerConfig',

    data(){ return {
        debug: false,

        ifaces: [],
        apps: [
          { title: "express", app: "express", disabled: false },
          { title: "apache", app: "apache", disabled: true },
          { title: "nginx", app: "nginx", disabled: true },
          { title: "proxy", app: "proxy", disabled: true },
          { title: "remote", app: "remote", disabled: true },
          { title: "custom", app: "custom", disabled: true },
        ]
    }},

    mounted(){
        this.loadNetworkInterfaces()
    },

    computed: {
        appStore(){ return useAppStore() },
        serverStore(){ return useServerStore() },
        ps4(){ return this.appStore.ps4 },
        server(){ return this.appStore.server },
        status(){ return this.serverStore.status },
    },

    watch: {
        'server.ip'(){ this.save() },
        'server.port'(){ this.save() },
        'server.app'(){ this.save() },
        'server.auto_scan_on_startup'(){ this.save() },
        'server.base_path'(){
            this.save()
            this.loadFiles()
        },
        'server.scan_subdir'(){
            this.save()
            this.loadFiles()
        },
        'server.prependFullPath'(){
            this.save()
            this.loadFiles()
        },
        'server.enableQueueScanner'(){
            this.save()
        },
        'server.readSFOHeader'(){
            this.save()
            this.loadFiles()
        }
    },

    methods: {
        async loadNetworkInterfaces(){
            try {
                this.ifaces = await api.listNetworkInterfaces()
            }
            catch(e){
                console.log('loadNetworkInterfaces failed', e)
                this.ifaces = []
            }

            if(this.ifaces && this.ifaces.length){
                // this.server.iface = this.ifaces[0]
            }
        },

        async selectBasePath(){
            const selected = await api.selectDirectory()
            let path = null

            if( typeof selected === 'string' )
                path = selected
            else if( selected && !selected.canceled )
                path = selected.filePaths ? selected.filePaths[0] : selected.path

            if( path )
                this.server.base_path = path
        },

        loadFiles(){
            this.serverStore.loadFiles(this.server.base_path)
            this.$message({
                type: 'success',
                message: this.$t('serverConfig.filesReloaded')
            });
        },

        async save(){
            console.log("Saving Local Server Configuration")
            this.appStore.setServer(this.server)
        },

        toggleServer(){
            this.$root.sendServer(this.status == 'running' ? 'stop' : 'start')
        },

        enterManuallyBasePath(){
            this.$prompt(this.$t('serverConfig.inputBasePath'), this.$t('serverConfig.basePathForServer'), {
                confirmButtonText: this.$t('common.ok'),
                cancelButtonText: this.$t('common.cancel'),
                // inputPattern: /[\w!#$%&'*+/=?^_`{|}~-]+(?:\.[\w!#$%&'*+/=?^_`{|}~-]+)*@(?:[\w](?:[\w-]*[\w])?\.)+[\w](?:[\w-]*[\w])?/,
                // inputErrorMessage: 'Invalid Email'
            }).then(({ value }) => {
                if(value){
                    this.server.base_path = value
                    this.$message({
                        type: 'success',
                        message: this.$t('serverConfig.basePathSet', { path: value })
                    });
                }
            }).catch(() => {
                this.$message({
                    type: 'info',
                    message: this.$t('serverConfig.inputCanceled')
                });
            });
        }

    }
}
</script>

<style lang="scss">
.input_base_path .el-form-item__content {
  width: calc(100% - 175px);
}
</style>
