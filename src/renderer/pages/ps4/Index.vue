<template>
<div>
    <h2>{{ $t('ps4LogsView.playstationApiLogs') }} </h2>

    <div class="mb-md">
        <el-button size="mini" icon="refresh" @click="reset"> {{ $t('ps4LogsView.resetLogs') }} </el-button>
        <el-button size="mini" icon="eye" @click="showData = !showData"> {{ $t('ps4LogsView.toggleData') }} </el-button>
    </div>

    <div v-for="(log,i) in logs" :key="i">
        <div v-if="showData" style="margin-bottom: 20px;">
            {{ log.time }} <br>
            <el-tag size="small" type="info">{{ log.msg }} </el-tag> <br>
            <pre>{{ log.data }}</pre>
        </div>

        <div v-if="!showData">
             {{ log.time }} | {{ log.msg }}
        </div>
    </div>
</div>
</template>

<script>
import { ipcRenderer } from 'electron'
import { pushCapped, DEFAULT_PS4_LOG_LIMIT } from '../../../shared/log-ring.js'

export default {
    name: 'PS4',

    data(){ return {
        showData: false,
        logs: [],
    }},

    mounted(){
        this.registerChannel()
    },

    methods: {
        registerChannel(){
            ipcRenderer.on('ps4', (event, { time, msg, data, type }) => {
                pushCapped(this.logs, { time, msg, data, type }, DEFAULT_PS4_LOG_LIMIT)
            })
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
