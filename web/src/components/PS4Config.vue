<template>
<div id='server_config'>


  <el-divider content-position="left">{{ $t('ps4Config.playstationConfiguration') }}</el-divider>

  <div class="q-pl-md">
  <el-form :inline="true" label-width="150px" size="small" label-position="left" @submit.prevent>
      <el-row :gutter="20">
          <el-col :span="10">
              <el-form-item :label="$t('ps4Config.playstationIp')">
                <el-input v-model="ps4.ip"></el-input>
              </el-form-item>
          </el-col>

          <el-col :span="10">
              <el-button size="small" :disabled="true"> <i class="fa fa-search" style="margin-right: 5px" /> {{ $t('ps4Config.searchPlaystation') }}</el-button>
          </el-col>
      </el-row>

      <el-row :gutter="20">
          <el-col :span="10">
              <el-form-item :label="$t('ps4Config.playstationApp')">
                  <el-select v-model="ps4.app" :placeholder="$t('ps4Config.targetApp')" default-first-option>
                      <el-option :label="app.value" :value="app.key" :disabled="app.disabled" v-for="app in ps4Apps" :key="app.key" />
                  </el-select>
              </el-form-item>
          </el-col>

          <el-col :span="9">
              <el-form-item :label="$t('ps4Config.appPort')">
                  <el-input v-model="ps4.port" :disabled="ps4.app != 'rpiOOP'" style="width: 150px"></el-input>
              </el-form-item>
          </el-col>

          <el-col :span="5">
              <el-button size="small" @click="checkPS4" style="width: 100%"> <i class="fa fa-spinner fa-spin" style="margin-right: 5px" v-if="testingConnection" />  {{ $t('ps4Config.testConnection') }}</el-button>
          </el-col>
      </el-row>


      <el-divider content-position="right">{{ $t('ps4Config.parameters') }}</el-divider>
      <el-row :gutter="20">
          <el-col :span="10">
              <el-form-item :label="$t('ps4Config.requestTimeout')" style="margin-bottom: 0px;">
                  <el-slider v-model="ps4.timeout" :format-tooltip="(val) => val + 'ms'"
                            :step="100" :min="2000" :max="8000" style="width:160px; display: inline-block"></el-slider> <br>
              </el-form-item>
          </el-col>

          <el-col :span="10">
              <el-form-item :label="$t('ps4Config.updateInterval')" style="margin-bottom: 0px;">
                  <el-slider v-model="ps4.update" :format-tooltip="(val) => val + 'ms'"
                            :step="100" :min="1000" :max="5000" style="width:160px; display: inline-block"></el-slider>
              </el-form-item>
          </el-col>
      </el-row>

      <el-row :gutter="20">
          <el-col :span="10">
              <p style="font-style: italic; font-size: 13px; color: #888">
                {{ $t('ps4Config.timeoutNote') }}
              </p>
          </el-col>

          <el-col :span="12">
              <p style="font-style: italic; font-size: 13px; color: #888">
                {{ $t('ps4Config.updateIntervalNote') }} <br>
              </p>
          </el-col>
      </el-row>

  </el-form>
  </div>

</div>
</template>

<script>
import { useAppStore } from '@/store'

export default {
    name: 'PS4Config',

    data(){ return {
        testingConnection: false,
        ps4Apps: [
            { value: 'PS4 RPI (flatZ)', key: 'rpi', disabled: false },
            { value: 'PS4 RPI (OOP)', key: 'rpiOOP', disabled: false },
            { value: 'PS4 GoldHEN', key: 'goldhen', disabled: false },
            { value: 'PS5 etaHEN', key: 'etaHEN', disabled: false },
            { value: 'PS4 IPI', key: 'ipi', disabled: true },
            { value: 'PS4 HB-Store', key: 'hbstore', disabled: true },
        ]
    }},

    computed: {
        appStore(){ return useAppStore() },
        ps4(){ return this.appStore.ps4 },
        server(){ return this.appStore.server },
    },

    watch: {
        'ps4.ip'(){ this.save() },
        'ps4.app'(val){
            if(val == 'rpi')
                this.ps4.port = this.ps4.port_rpi

            if(val == 'rpiOOP')
                this.ps4.port = this.ps4.port_rpiOOP

            if(val == 'etaHEN'){
                this.ps4.port = this.ps4.port_etahen ?? 9090
                this.server.enableQueueScanner = false
            }

            if(val == 'goldhen'){
                this.ps4.port = this.ps4.port_goldhen ?? 9090
                this.server.enableQueueScanner = false
                this.server.readSFOHeader = true
            }

            this.save()
        },
        'ps4.port'(){
            if(this.ps4.app == 'rpiOOP')
              this.ps4.port_rpiOOP = this.ps4.port

            this.save()
        },
        'ps4.timeout'(){ this.save() },
        'ps4.update'(){ this.save() },
    },

    methods: {
        save(){
            console.log("Save PS4 Configuration")
            this.appStore.setPs4(this.ps4)
        },

        async checkPS4(){
            this.testingConnection = true

            if( this.appStore.isPS5 ){
                try {
                    await this.$ps5.checkPS5()
                    this.testingConnection = false
                    this.$root.log("PS5 is accessible", null)
                    this.$message({ message: this.$t('ps4Config.ps5Accessible'), type: 'success' })
                }
                catch(e){
                    this.testingConnection = false
                    console.log(e)
                    this.$root.log("Check Playstation: PS5 is not accessible", e)
                    this.$message({ message: this.$t('ps4Config.ps5NotAccessible'), type: 'error' })
                }
                return
            }

            if( this.appStore.getPS4TargetApp == 'goldhen' ){
                try {
                    await this.$ps4_goldhen.checkPS4()
                    this.testingConnection = false
                    this.$root.log("PS4 is accessible", null)
                    this.$message({ message: this.$t('ps4Config.ps4Accessible'), type: 'success' })
                }
                catch(e){
                    this.testingConnection = false
                    console.log(e)
                    this.$root.log("Check Playstation: PS4 is not accessible", e)
                    this.$message({ message: this.$t('ps4Config.ps4NotAccessible'), type: 'error' })
                }
                return
            }

            this.$ps4.checkPS4()
                .then( (res) => {
                    this.testingConnection = false
                    this.$root.log("PS4 is accessible", { status: res.status, statusText: res.statusText })
                    this.$message({ message: this.$t('ps4Config.ps4Accessible'), type: 'success' })
                })
                .catch( e => {
                    this.testingConnection = false
                    this.$root.log("Check Playstation: PS4 is not accessible", e)
                    this.$message({ message: this.$t('ps4Config.ps4NotAccessible'), type: 'error' })
                })
        },

    }
}
</script>

<style lang="css" scoped>
</style>
