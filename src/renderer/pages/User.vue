<template >
<div>

    <div style="margin-bottom: 20px;">
      <img :src="$root.getImage('assets/kofi.svg')" class="cursor-pointer" @click="$root.open(links.kofi)" />
    </div>

    <h2>{{ $t('userView.heading') }}</h2>
    <el-divider content-position="left" v-if="false"> {{ $t('userView.heading') }} </el-divider>

    {{ $t('userView.hello') }} <br>
    <br>
    {{ $t('userView.journey') }} <br>
    {{ $t('userView.downloads1') }} <br>
    <small style="font-size: 90%">{{ $t('userView.downloads2') }} </small><br>
    <small style="font-size: 90%">{{ $t('userView.downloads3') }} </small><br>
    {{ $t('userView.thanks') }} <br>
    <br>
    {{ $t('userView.changesIntro') }} <br>
    {{ $t('userView.delayed') }} <br>
    {{ $t('userView.kofiGoal') }} <br>
    {{ $t('userView.kofiGoalFaster') }} <br>
    <br>
    {{ $t('userView.userProfileNote') }}<br>
    
    <el-divider />

    <h2 style="font-size: 20px"> {{ $t('userView.whatsComing') }} </h2>
    {{ $t('userView.ps5SupportTitle') }}<br>
    {{ $t('userView.ps5SupportText') }} <br>
    
    <div class="space-50" />

    {{ $t('userView.serialTitle') }} <br>
    {{ $t('userView.serialText') }} <br>
    
    <div class="space-50" />

    {{ $t('userView.apiTitle') }} <br>
    {{ $t('userView.apiText') }} <br>
    
    <div class="space-50" />

    {{ $t('userView.translationTitle') }} <br>
    {{ $t('userView.translationText') }} <br>

    <div class="space-50" />

    {{ $t('userView.hostsTitle') }} <br>
    {{ $t('userView.hostsText') }} <br>

    <div class="space-50" />

    {{ $t('userView.ftpTitle') }} <br>
    {{ $t('userView.ftpText') }} <br>
    
    <div class="space-50" />

    {{ $t('userView.cheatsTitle') }} <br>
    {{ $t('userView.cheatsText') }} <br>

    <div class="space-30" /> 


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

</div>
</template>

<script>
import { get } from 'vuex-pathify'
import links from '@/../config/links'

export default {
  name: "User",

  data(){ return {
      links,
  }},

  computed: {
      app: get('app'),
  },

  methods: {

  }
}
</script>

<style lang="scss" scoped>
</style>
