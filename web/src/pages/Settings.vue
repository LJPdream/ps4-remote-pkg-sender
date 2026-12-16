<template >
<div>

    <AppConfig />

    <el-divider />

    <el-row>
      <el-col :span="8">
        <div>
          <img :src="$root.getImage('assets/rpsV2.svg')" style="width: 230px; margin-bottom: 20px;" />
        </div>
        <img :src="$root.getImage('assets/buymeashisha.svg')" class="cursor-pointer" @click="$root.open(links.kofi)" />
        <img :src="$root.getImage('assets/platform.svg')" class="cursor-pointer" @click="$root.open(links.github_releases)" />
        <br>
        <img :src="'https://img.shields.io/github/commits-since/gkiokan/ps4-remote-pkg-sender/v'+$root.versions.app" class="cursor-pointer" @click="$root.open(links.github_releases_latest)" />
        <img src="https://img.shields.io/github/last-commit/gkiokan/ps4-remote-pkg-sender" class="cursor-pointer" @click="$root.open(links.github_repo)" />
        <br>
        <br>
        <img :src="$root.getImage('assets/kofi.svg')" class="cursor-pointer" @click="$root.open(links.kofi)" />

      </el-col>
      <el-col :span="16">
          {{ $t('settingsView.thankYou1') }} <br>
          <br>
          {{ $t('settingsView.thankYou2') }} <br>
          <br>
          {{ $t('settingsView.thankYou3') }} <br>
          {{ $t('settingsView.thankYou4') }} <br>
          {{ $t('settingsView.thankYou5') }} <br>
          {{ $t('settingsView.thankYou6') }} <br>

      </el-col>
    </el-row>


    <el-divider />

    <el-button size="small" @click="resetConfig"> {{ $t('settingsView.resetAppSettings') }} </el-button>

    <div v-if="app.config.showConfigObject">
        <div style="height: 40px" />
        <el-divider content-position="left">{{ $t('settingsView.currentSettingsObject') }}</el-divider>
        <div style="white-space: pre" v-html="$helper.prettyPrint(app)" />
    </div>

</div>
</template>

<script>
import links from '@/links'
import { useAppStore } from '@/store'
import AppConfig from '@/components/AppConfig.vue'

export default {
  name: "Settings",

  components: {
    AppConfig,
  },

  data(){ return {
      links,
  }},

  computed: {
      appStore(){ return useAppStore() },
      app(){ return this.appStore.$state },
  },

  methods: {
      resetConfig(){
          this.appStore.resetConfig()
      },
  }
}
</script>

<style lang="scss" scoped>
</style>
