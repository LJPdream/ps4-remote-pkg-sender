<template>
<div>
    <div class="mb-md">
        {{ $t('debugView.filesFound', { count: serverFiles.length }) }} <br>
        {{ $t('debugView.filesServing', { count: servingFiles.length }) }} <br>
    </div>

    {{ $t('debugView.serverIs') }} <el-tag size="small" :type="$helper.getServerStatusType(running)" >{{ running }}</el-tag> {{ $t('debugView.on', { ip: ip, port: port }) }}<br>

    <br>
    <el-button size="small" @click="$emit('hearthbeat')"> {{ $t('debugView.checkHeartbeat') }} </el-button> {{ hb }} <br>
    <br>
    <el-button size="small" @click="startServer"> {{ $t('debugView.startServer') }} </el-button>
    <el-button size="small" @click="$emit('stopServer')"> {{ $t('debugView.stopServer') }} </el-button>
    <el-button size="small" @click="$emit('restartServer')"> {{ $t('debugView.restartServer') }} </el-button>

</div>
</template>

<script>
import { useAppStore, useServerStore } from '@/store'

export default {
  name: 'Debug',

  computed: {
      appStore(){ return useAppStore() },
      serverStore(){ return useServerStore() },
      ip(){ return this.appStore.server.ip },
      port(){ return this.appStore.server.port },
      serverFiles(){ return this.serverStore.serverFiles },
      servingFiles(){ return this.serverStore.servingFiles },
      running(){ return this.serverStore.status },
      hb(){
          return 'http://' + this.ip + ':' + this.port + '/hb'
      }
  },

  methods: {
      startServer(){
          if(String(this.ip).length == 0 || String(this.port).length == 0){
              let error = this.$t('serverWindow.serverCannotStart')
              this.serverStore.addLog(error)
              this.$message({ type: 'warning', message: error });
              return
          }

          this.$emit('startServer')
      },
  }
}
</script>

<style lang="css" scoped>
</style>
