<template>
<div>
    <i class="fab fa-playstation" style="font-size: 40px; margin-bottom: 10px;" v-if="false" />

    <div style="background: #222; padding: 10px 20px; text-align: center; margin-bottom: 20px;">
      <img :src="$root.getImage('assets/rpsV2.png')" style="width: 180px; margin: 0 auto;" />
    </div>

    <h2>{{ $t('infoView.information') }}</h2>
    {{ $t('infoView.app') }}: {{ $root.versions.app }} <br>
    {{ $t('infoView.electron') }}: {{ $root.versions.tauri }} <br>
    {{ $t('infoView.electronWebpack') }}: {{ platformArch }} <br>
    {{ $t('infoView.platform') }}: {{ platform }} <br>
    <br>
    {{ $t('infoView.runtime', { time: time }) }} <br>
    {{ $t('infoView.started', { started: started }) }} <br>
    <br>
    <el-divider />

    {{ $t('infoView.thanksCommunity') }} <br>

    <el-divider />

    {{ $t('infoView.thanksDevelopers') }}<br>
     <br>
    {{ $t('infoView.thanksTesters') }} <br>
    <br>
    {{ $t('infoView.thanksSamDaniel') }} <br>
    <br>
    {{ $t('infoView.thanksCommunityFeedback') }}
    <br>
    <el-divider />

    {{ $t('infoView.thanksWife') }}

    <el-divider />

    <el-button size="small" @click="crash" v-if="false"> {{ $t('infoView.crashIt') }} </el-button>

    <template v-if="debug">
      <pre>{{ ps4 }}</pre>
      <pre>{{ server }}</pre>
    </template>
</div>
</template>

<script>
import { api } from '@/api'
import { useAppStore } from '@/store'

export default {
  name: 'Info',

  data(){ return {
      debug: false,
      platformInfo: null,
  }},

  computed: {
      appStore(){ return useAppStore() },
      started(){ return this.appStore.started },
      time(){ return this.appStore.time },
      server(){ return this.appStore.server },
      ps4(){ return this.appStore.ps4 },
      platformArch(){
        return this.platformInfo ? (this.platformInfo.arch || '') : ''
      },
      platform(){
        return this.$root.versions.os || (this.platformInfo ? `${this.platformInfo.osType || ''} ${this.platformInfo.osRelease || ''}`.trim() : '')
      },
  },

  async mounted(){
      try {
          this.platformInfo = await api.platformInfo()
      }
      catch(e){
          console.log('platformInfo unavailable', e)
      }
  },

  methods: {
      crash(){
          // process.crash() is not available in the Tauri renderer.
          console.log('Crash it!')
      },
  }

}
</script>

<style lang="css" scoped>
</style>
