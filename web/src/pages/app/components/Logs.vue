<template>
<div>

    <div class="mb-md">
        <el-button size="small" @click="resetLogs"> {{ $t('logsView.resetLogs') }} </el-button>
    </div>

    <div class="log" v-for="(log,i) in logs" :key="i">
        {{ log.time }} | {{ log.message }}
    </div>

</div>
</template>

<script>
import { useServerStore } from '@/store'

export default {
    name: 'Logs',

    computed: {
        serverStore(){ return useServerStore() },
        logs(){ return this.serverStore.logs },
    },

    methods: {
        resetLogs(){
            this.serverStore.resetLogs()
        },
    },
}
</script>

<style lang="scss" scoped>
.log {
    display: block;
    margin-bottom: 2px;
}
</style>
