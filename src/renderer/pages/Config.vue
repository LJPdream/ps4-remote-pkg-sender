<template>
<div style='max-width: 960px'>

  <ServerConfig />

  <div style="height: 30px" />

  <PS4Config />

  <el-divider />

  <el-button size="mini" @click="save" v-if="false">{{ $t('configView.saveConfiguration') }} </el-button>

  <el-button size="mini" @click="reset">{{ $t('configView.resetConfiguration') }}</el-button>

</div>
</template>

<script>
import { get } from 'vuex-pathify'

export default {
    name: 'Config',

    computed: {
        app: get('app'),
        server: get('app/server'),
    },

    methods: {
        save(){
            console.log("Saving Local Server Configuration")
            // this.$store.dispatch('app/setServer', this.server)
            this.$store.dispatch('app/save')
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
                    this.$store.dispatch('app/reset')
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
