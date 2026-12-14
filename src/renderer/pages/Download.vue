<template>
<div>

  <h2>{{ $t('downloadView.downloads') }}</h2>

  <el-row>
    <el-col style="width: 240px;">
        <img :src="$root.getImage('assets/rpi.png')" class="icon0" />
    </el-col>
    <el-col :span="12">
        <b>{{ $t('downloadView.rpiTitle') }}</b> {{ $t('downloadView.byFlatZ') }} <br>
        <br>
        {{ $t('downloadView.rpiDescription1') }} <br>
        {{ $t('downloadView.rpiDescription2') }} <br>
        {{ $t('downloadView.rpiDescription3') }} <br>
        <br>
        {{ $t('downloadView.rpiDescription4') }} <br>
        <br>
        <el-button @click="$root.open(links.ps4_rpi)"> {{ $t('common.download') }} </el-button>
        <el-button @click="$root.open(links.ps4_rpi_github)"> {{ $t('common.github') }} </el-button>
    </el-col>
  </el-row>

  <div style="height: 40px" />

  <el-row>
    <el-col style="width: 240px;">
        <img :src="$root.getImage('assets/rpioop.png')" class="icon0" />
    </el-col>
    <el-col :span="12">
        <b>{{ $t('downloadView.rpiOopTitle') }}</b> {{ $t('downloadView.byNjzydark') }} <br>
        <br>
        {{ $t('downloadView.rpiOopDescription1') }} <br>
        {{ $t('downloadView.rpiOopDescription2') }} <br>
        {{ $t('downloadView.rpiOopDescription3') }} <br>
        <br>
        <el-button @click="$root.open(links.ps4_rpioop_njzydark)"> {{ $t('common.download') }} </el-button>
        <el-button @click="$root.open(links.ps4_rpioop_github_njzydark)"> {{ $t('common.github') }} </el-button>
    </el-col>
  </el-row>

  <div style="height: 40px" />

  <el-row>
    <el-col style="width: 240px;">
        <img :src="$root.getImage('assets/rpioop.png')" class="icon0" />
    </el-col>
    <el-col :span="12">
        <b>{{ $t('downloadView.rpiOopTitle') }}</b> {{ $t('downloadView.byBackporter') }}<br>
        <br>
        {{ $t('downloadView.rpiOopBackporterDescription1') }} <br>
        {{ $t('downloadView.rpiOopBackporterDescription2') }} <br>
        <br>
        {{ $t('downloadView.rpiOopBackporterDescription3') }} <br>
        <br>
        <el-button @click="$root.open(links.ps4_rpioop)"> {{ $t('common.download') }} </el-button>
        <el-button @click="$root.open(links.ps4_rpioop_github)"> {{ $t('common.github') }} </el-button>
    </el-col>
  </el-row>

  <div style="height: 40px" />

  <el-row>
    <el-col style="width: 240px;">
        <img :src="$root.getImage('assets/hb.png')" class="icon0" />
    </el-col>
    <el-col :span="12">
        <b>{{ $t('downloadView.hbStoreTitle') }}</b> {{ $t('downloadView.byLightningMods') }} <br>
        <br>
        {{ $t('downloadView.hbStoreDescription1') }} <br>
        <br>
        {{ $t('downloadView.hbStoreDescription2') }} <br>
        {{ $t('downloadView.hbStoreDescription3') }} <br>
        <br>
        <el-button @click="$root.open(links.ps4_hbstore)"> {{ $t('common.download') }} </el-button>
        <el-button @click="$root.open(links.pkgzone)" > {{ $t('downloadView.visitPkgZone') }} </el-button>
    </el-col>
  </el-row>

  <div style="height: 40px" />  

  <el-row>
    <el-col style="width: 240px;">
        <img :src="$root.getImage('assets/hb-store-cdn-server.jpeg')" class="icon0" />
    </el-col>
    <el-col :span="12">
        <b>{{ $t('downloadView.hbStoreCdnTitle') }}</b> {{ $t('downloadView.byGkiokan') }} <br>
        <br>
        {{ $t('downloadView.hbStoreCdnDescription1') }} <br>
        {{ $t('downloadView.hbStoreCdnDescription2') }} <br>
        {{ $t('downloadView.hbStoreCdnDescription3') }}<br>
        <br>
        <i style="font-style: italic;">{{ $t('downloadView.hbStoreCdnCliNote') }}</i> <br>
        <br>
        <el-button @click="$root.open(links.hb_store_cdn_server_latest)"> {{ $t('common.download') }} </el-button>
        <el-button @click="$root.open(links.hb_store_cdn_server_repo)" > {{ $t('downloadView.cdnServer') }} </el-button>
        <el-button @click="$root.open(links.hb_store_cdn_server_cli_repo)" > {{ $t('downloadView.cdnServerCli') }} </el-button>
    </el-col>
  </el-row>

  <div style="height: 40px" />

  <el-row>
    <el-col style="width: 240px;">
        &nbsp;
    </el-col>
    <el-col :span="12">
        <b>{{ $t('downloadView.yourAppHere') }}</b> <br>
        <br>
        {{ $t('downloadView.yourAppHereDescription1') }} <br>
        {{ $t('downloadView.yourAppHereDescription2', { legacy: 'Gkiokan#0735', current: 'gkiokan' }) }}<br>

    </el-col>
  </el-row>

  <div style="height: 40px" />
</div>
</template>

<script>
import links from '@/../config/links'

export default {
    name: 'Download',

    data(){ return {
        links,
    }},

    methods: {

    }
}
</script>

<style lang="scss" scoped>
b {
  font-weight: bold;
}

.icon0 {
  display: block;
  width: 200px; height: 200px;
  border-radius: 4px;
}
</style>
