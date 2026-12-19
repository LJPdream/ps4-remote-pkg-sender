<template>
<div class="titleBar" data-tauri-drag-region>
    <div class="alternative_title_bar draggable" data-tauri-drag-region>
        <div class="title" data-tauri-drag-region> {{ $t('titleBar.title') }} </div>
    </div>

    <div class='mac' :class="{ 'chromatic' : platform == 'mac-chromatic' }" v-if="platform == 'mac' || platform =='mac-chromatic'">
        <div class="" @click="close"></div>
        <div class="" @click="min"></div>
        <div class="" @click="max"></div>
    </div>

    <div class='win' v-if="platform == 'win'">
        <div class="" @click="min"> <i class="far fa-window-minimize" /> </div>
        <div class="" @click="max"> <i class="far fa-window-maximize" /> </div>
        <div class="" @click="close"> <i class="fas fa-times" /> </div>
    </div>
</div>
</template>

<script>
import { api } from '@/api'
import { useAppStore } from '@/store'

export default {
    name: 'TitleBar',

    data(){ return {
        platform: '',
    }},

    computed: {
        appStore(){ return useAppStore() },
        style(){ return this.appStore.config.titleBar },
    },

    watch:{
        style(){ this.getChoosenStyle() }
    },

    mounted(){
        this.getChoosenStyle()
    },

    methods: {
        getChoosenStyle(){
            if(this.style == 'default')
              this.platform = navigator.userAgent.includes('Mac') ? 'mac' : 'win'
            else
              this.platform = this.style
        },

        close(){
            api.windowControl('close', 'main')
        },

        min(){
            api.windowControl('minimize', 'main')
        },

        max(){
            api.windowControl('maximize', 'main')
        },

    }
}
</script>

<style lang="css" scoped>
</style>
