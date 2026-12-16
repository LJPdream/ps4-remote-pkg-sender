<template>
<div style='max-width: 960px'>

  <ServerConfig />

  <div style="height: 30px" />

  <PS4Config />

  <el-divider />

  <el-button size="small" @click="save" v-if="false">{{ $t('configView.saveConfiguration') }} </el-button>

  <el-button size="small" @click="reset">{{ $t('configView.resetConfiguration') }}</el-button>

</div>
</template>

<script>
import { useAppStore } from '@/store'
import ServerConfig from '@/components/ServerConfig.vue'
import PS4Config from '@/components/PS4Config.vue'

export default {
    name: 'Config',

    components: {
        ServerConfig,
        PS4Config,
    },

    computed: {
        appStore(){ return useAppStore() },
        app(){ return this.appStore },
        server(){ return this.appStore.server },
    },

    methods: {
        save(){
            console.log("Saving Local Server Configuration")
            this.appStore.save()
        },

        reset(){
          this.$confirm(this.$t('configView.resetConfirmMessage'), this.$t('configView.resetConfiguration'),
                {
                  confirmButtonText: this.$t('common.ok'),
                  cancelButtonText: this.$t('common.cancel'),
                  type: 'warning',
                  center: true,
                })
                .then(() => {
                    console.log("Reset Local Server Configuration")
                    this.appStore.resetServer()
                    this.$root.sendServer('stop')
                    this.$message({
                      type: 'success',
                      message: this.$t('configView.resetDone')
                    });
                })
                .catch(() => {
                    // this.$message({
                    //   type: 'info',
                    //   message: 'Reset action canceled'
                    // });
                });
        }
    }
}
</script>
