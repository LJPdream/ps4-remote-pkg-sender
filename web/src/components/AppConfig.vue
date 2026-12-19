<template>
<div id='server_config'>

  <el-divider content-position="left">{{ $t('appConfig.applicationSettings') }}</el-divider>
  <div class="q-pl-md">
  <el-form :inline="true" label-width="150px" size="small" label-position="left" @submit.prevent>
      <el-row>
        <el-col :span="8">
            <el-form-item :label="$t('appConfig.language')">
              <el-select v-model="config.lang" :placeholder="$t('appConfig.language')" default-first-option>
                  <el-option :label="lang.value" :value="lang.key" :disabled="lang.disabled" v-for="lang in languages" :key="lang.key" />
              </el-select>
            </el-form-item>
        </el-col>
        <el-col :span="16">
            <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px">
              {{ $t('appConfig.languageNote') }}
            </p>
        </el-col>
      </el-row>

      <el-row>
        <el-col :span="8">
            <el-form-item :label="$t('appConfig.style')">
              <el-select v-model="config.style" :placeholder="$t('appConfig.style')" default-first-option>
                  <el-option :label="$t('appConfig.lightMode')" value="light" />
                  <el-option :label="$t('appConfig.darkMode')" value="dark" />
                  <el-option :label="$t('appConfig.pureBlack')" value="pureblack" />
              </el-select>
            </el-form-item>
        </el-col>
        <el-col :span="16">
            <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px">
              {{ $t('appConfig.styleNote') }}
            </p>
        </el-col>
      </el-row>

      <el-row>
        <el-col :span="8">
            <el-form-item :label="$t('appConfig.style')">
              <el-select v-model="config.titleBar" :placeholder="$t('appConfig.titleBar')" default-first-option>
                  <el-option :label="$t('appConfig.systemDefault')" value="default" />
                  <el-option :label="$t('appConfig.mac')" value="mac" />
                  <el-option :label="$t('appConfig.macChromatic')" value="mac-chromatic" />
                  <el-option :label="$t('appConfig.windowsLinux')" value="win" />
                  <el-option :label="$t('appConfig.none')" value="none" />
              </el-select>
            </el-form-item>
        </el-col>
        <el-col :span="16">
            <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px">
              {{ $t('appConfig.titleBarNote') }}
            </p>
        </el-col>
      </el-row>
  </el-form>
  </div>


  <!--
    ***************************
    Features
    ***************************
  -->
  <el-divider content-position="left">{{ $t('appConfig.featureList') }}</el-divider>
  <div class="q-pl-md">
  <el-form :inline="true" label-width="150px" size="small" label-position="left" @submit.prevent>
      <el-row>
        <el-col :span="8">
            <el-form-item :label="$t('appConfig.notifications')">
                <el-checkbox v-model="config.enableSystemNotifications"> {{ $t('appConfig.enableSystemNotifications') }} </el-checkbox>
            </el-form-item>
        </el-col>
        <el-col :span="16">
            <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px">
              {{ $t('appConfig.enableSystemNotificationsNote') }}
            </p>
        </el-col>
      </el-row>

      <el-row>
        <el-col :span="8">
            <el-form-item :label="$t('appConfig.externalLinks')">
                <el-checkbox v-model="config.enableExternalLinks"> {{ $t('appConfig.enableExternalLinks') }} </el-checkbox>
            </el-form-item>
        </el-col>
        <el-col :span="16">
            <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px">
              {{ $t('appConfig.enableExternalLinksNote') }}
            </p>
        </el-col>
      </el-row>

      <el-row>
          <el-col :span="8">
              <el-form-item :label="$t('appConfig.hbStore')">
                  <el-checkbox v-model="config.useHB"> {{ $t('appConfig.enableHbStore') }}</el-checkbox>
              </el-form-item>
          </el-col>
          <el-col :span="16">
              <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px">
                {{ $t('appConfig.enableHbStoreNote') }}
              </p>
          </el-col>
      </el-row>

      <el-row v-if="config.useHB">
          <el-col :span="8">
              <el-form-item :label="$t('appConfig.hbStoreMode')">
                  <el-select v-model="config.useHBMode" :placeholder="$t('appConfig.mode')" default-first-option>
                      <el-option :label="$t(mode.value)" :value="mode.key" :disabled="mode.disabled" v-for="mode in HBModes" :key="mode.key" />
                  </el-select>
              </el-form-item>
          </el-col>

          <el-col :span="16">
              <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px" v-if="config.useHBMode == 'legacy'">
                  <b>{{ $t('appConfig.legacyMode') }}</b> {{ $t('appConfig.legacyModeNote') }} <br>
              </p>
              <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px" v-if="config.useHBMode == 'refactored'">
                  <b>{{ $t('appConfig.refactoredMode') }}</b> {{ $t('appConfig.refactoredModeNote') }} <br>
              </p>
              <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px" v-if="config.useHBMode == 'pkg-zone'">
                  <b>{{ $t('appConfig.pkgZone') }}</b> {{ $t('appConfig.pkgZoneNote') }} <br>
              </p>
              <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px" v-if="config.useHBMode == 'custom'">
                  <b>{{ $t('appConfig.customMode') }}</b> {{ $t('appConfig.customModeNote') }} <br>
              </p>
          </el-col>
      </el-row>

      <el-row v-if="config.useHB && config.useHBMode">
          <el-col :span="8">
              <el-form-item :label="$t('appConfig.hbStoreCdn')" class="full-width full-width-150">
                  <el-input v-model="config.useHBRoot" style="width: 100%;" v-if="config.useHBMode != 'custom'" :disabled="config.useHBMode == 'pkg-zone'"> </el-input>
                  <el-input v-model="config.useHBCustomRoot" style="width: 100%;" v-if="config.useHBMode == 'custom'"> </el-input>
              </el-form-item>
          </el-col>

          <el-col :span="16">
              <p style="font-style: italic; font-size: 13px; color: #888; padding-top: 5px; padding-left: 30px;">
                  {{ $t('appConfig.hbStoreCdnNote') }}
              </p>
          </el-col>
      </el-row>

      <div style="height: 30px" />

      <div>
          <el-form-item :label="$t('appConfig.showConfigObject')" label-width="300px">
              <el-checkbox v-model="config.showConfigObject"> {{ $t('appConfig.showConfigObjectCheckbox') }} </el-checkbox>
          </el-form-item>
      </div>

  </el-form>
  </div>

  <template v-if="debug">
      <pre>Config {{ config }}</pre>
  </template>

</div>
</template>

<script>
import { useAppStore, useLangStore } from '@/store'

export default {
    name: 'AppConfig',

    data(){ return {
        debug: false,

        languages: [
            { key: 'en', value: 'English', disabled: false },
            { key: 'zh-CN', value: '简体中文', disabled: false },
            { key: 'de', value: 'German', disabled: true },
            { key: 'fr', value: 'French', disabled: true },
            { key: 'sp', value: 'Spain', disabled: true },
            { key: 'tr', value: 'Turkish', disabled: true },
            { key: 'gr', value: 'Greek', disabled: true },
        ],

        HBModes: [
            // { key: 'legacy', value: 'Legacy', disabled: true},  // #deprecated
            { key: 'refactored', value: 'appConfig.modeRefactored', disabled: false },
            { key: 'pkg-zone', value: 'appConfig.modePkgZone', disabled: false },
            { key: 'custom', value: 'appConfig.modeCustomCdn', disabled: false },
        ]
    }},

    computed: {
        appStore(){ return useAppStore() },
        langStore(){ return useLangStore() },
        config(){ return this.appStore.config },
    },

    watch: {
        'config.lang'(){
            this.langStore.setLocale(this.config.lang)
            this.save()
        },
        'config.style'(){ this.save() },
        'config.titleBar'(){ this.save() },
        'config.useHB'(){ this.save() },
        'config.useHBMode'(){
            if( this.config.useHBMode == 'pkg-zone' )
                this.config.useHBRoot = 'http://api.pkg-zone.com/'

            this.save()
        },
        'config.useHBRoot'(){ this.save() },
        'config.useHBCustomRoot'(){ this.save() },
        'config.showConfigObject'(){ this.save() },
        'config.enableExternalLinks'(){ this.save() },
        'config.enableSystemNotifications'(){ this.save() },
    },

    methods: {
        save(){
            console.log("Saving App Configuration")
            this.appStore.setConfig(this.config)
        },

    }
}
</script>

<style lang="scss">

</style>
