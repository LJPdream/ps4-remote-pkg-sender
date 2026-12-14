<template>
<div>
    <i class="fab fa-playstation" style="font-size: 40px; margin-bottom: 10px;" v-if="false" />

    <div style="background: #222; padding: 10px 20px; text-align: center; margin-bottom: 20px;">
      <img :src="$root.getImage('assets/rpsV2.png')" style="width: 180px; margin: 0 auto;" />
    </div>

    <h2>{{ $t('infoView.information') }}</h2>
    {{ $t('infoView.app') }}: {{ $root.versions.app }} <br>
    {{ $t('infoView.electron') }}: {{ $root.versions.electron }} <br>
    {{ $t('infoView.electronWebpack') }}: {{ $root.versions.electronWebpack }} <br>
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

    <el-button size="mini" @click="crash" v-if="false"> {{ $t('infoView.crashIt') }} </el-button>

    <template v-if="debug">
      <pre>{{ ps4 }}</pre>
      <pre>{{ server }}</pre>
    </template>
</div>
</template>

<script>
import { get } from 'vuex-pathify'
import os from 'os'

export default {
  name: 'Info',

  data(){ return {
      debug: false,
  }},

  computed: {
      started: get('app/started'),
      time: get('app/time'),
      server: get('app/server'),
      ps4: get('app/ps4'),
      platform(){
        return os.type() + ' ' + os.release() + ' ' + os.platform()
      },
  },

  methods: {
      crash(){
          alert("Crashing" + { crash: true })
          process.crash()
      },
  }

}
</script>

<style lang="css" scoped>
</style>
