<template>
<div>
    <div class="mb-md">
        {{ $t('debugView.filesFound', { count: serverFiles.length }) }} <br>
        {{ $t('debugView.filesServing', { count: servingFiles.length }) }} <br>
    </div>

    {{ $t('debugView.serverIs') }} <el-tag size="mini" :type="$helper.getServerStatusType(running)" >{{ running }}</el-tag> {{ $t('debugView.on', { ip: ip, port: port }) }}<br>
    
    <br>
    <el-button size="mini" @click="$emit('hearthbeat')"> {{ $t('debugView.checkHeartbeat') }} </el-button> {{ hb }} <br>
    <br>
    <el-button size="mini" @click="startServer">{{ $t('debugView.startServer') }} </el-button>
    <el-button size="mini" @click="$emit('stopServer')"> {{ $t('debugView.stopServer') }} </el-button>
    <el-button size="mini" @click="$emit('restartServer')"> {{ $t('debugView.restartServer') }} </el-button>

</div>
</template>

<script>
import { get } from 'vuex-pathify'

export default {
  name: 'Debug',

  computed: {
      ip: get('app/server.ip'),
      port: get('app/server.port'),
      serverFiles: get('server/serverFiles'),
      servingFiles: get('server/servingFiles'),
      running: get('server/status'),
      hb(){
          return 'http://' + this.ip + ':' + this.port + '/hb'
      }
  },

  methods: {
      startServer(){
          if(this.ip.length == 0 || this.port.length == 0){
              let error = this.$t('serverWindow.serverCannotStart')
              this.$store.dispatch('server/addLog', error)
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
