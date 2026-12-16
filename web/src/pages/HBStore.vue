<template>
<div class='hb_store_wrapper'>

    <HBStoreRefactored />

</div>
</template>

<script>
import { useAppStore } from '@/store'
import HBStoreRefactored from '@/components/HBStoreRefactored.vue'

export default {
    name: 'HBStore',

    components: {
        HBStoreRefactored,
    },

    data(){ return {

    }},

    computed: {
        appStore(){ return useAppStore() },
        app(){ return this.appStore },
        mode(){ return this.appStore.config.useHBMode },
        hb_root(){ return this.appStore.config.useHBRoot },
        hb_custom(){ return this.appStore.config.useHBCustomRoot },
        api(){
            if( this.mode == 'custom' )
                return this.hb_custom

            return this.hb_root
        },
    },

}
</script>

<style lang="scss" scoped>

</style>
