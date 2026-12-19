<template>
<div>
    <h2>{{ $t('ps4LogsView.playstationApiLogs') }} </h2>

    <div class="mb-md">
        <el-button size="small" @click="reset"> <i class="fa fa-sync-alt" style="margin-right: 5px" /> {{ $t('ps4LogsView.resetLogs') }} </el-button>
        <el-button size="small" @click="showData = !showData"> <i class="fa fa-eye" style="margin-right: 5px" /> {{ $t('ps4LogsView.toggleData') }} </el-button>
    </div>

    <div v-for="(log,i) in logs" :key="i">
        <div v-if="showData" style="margin-bottom: 20px;">
            {{ log.time }} <br>
            <el-tag size="small" type="info">{{ log.msg }} </el-tag> <br>
            <pre>{{ log.data }}</pre>
        </div>

        <div v-if="!showData">
             {{ log.time }} | {{ log.msg }}
        </div>
    </div>
</div>
</template>

<script>
import { api } from '@/api'
import { pushCapped, DEFAULT_PS4_LOG_LIMIT } from '@/utils/list'

export default {
    name: 'PS4',

    data(){ return {
        showData: false,
        logs: [],
        unlisten: null,
    }},

    mounted(){
        this.registerChannel()
    },

    beforeUnmount(){
        if( typeof this.unlisten === 'function' )
            this.unlisten()
    },

    methods: {
        async registerChannel(){
            try {
                const unlisten = await api.onEvent('ps4-log', (entry) => {
                    if( !entry ) return
                    pushCapped(this.logs, entry, DEFAULT_PS4_LOG_LIMIT)
                })

                if( typeof unlisten === 'function' )
                    this.unlisten = unlisten
            }
            catch(e){
                console.log('ps4-log listener unavailable', e)
            }
        },

        reset(){
            this.logs = []
        },

    }
}
</script>

<style lang="scss" scoped>
pre {
  font-size: 13px;
  padding: 5px;
  border-radius: 3px;
  border: 1px solid rgba(125,125,125,.5);
}
</style>
