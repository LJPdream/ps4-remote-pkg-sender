<template>
<div class="main_drag_and_drop_overlay">

    <div class="close">
        <el-button size="small" @click="$emit('close')"> {{ $t('common.close') }} </el-button>
    </div>

    <div class="inner">
        <div class="big mb-2">  {{ title }} </div>

        <div class="space">
            {{ $t('dragAndDrop.filesWillBeAdded') }} <b class="text-success"> {{ $t('dragAndDrop.serverDraggedTab') }} </b>

            <el-row class="space" v-if="isDragged">
                <el-button type="success active" size="default" @click="addFiles"> <i class="fa fa-plus" style="margin-right: 5px" /> {{ $t('dragAndDrop.yesAddAllFiles') }} </el-button>
                <el-button size="default" @click="$emit('close')"> <i class="fa fa-times" style="margin-right: 5px" /> {{ $t('dragAndDrop.nopeCancel') }} </el-button>
            </el-row>
        </div>

        <div class="icon" style="margin-bottom: 30px" v-if="!isDragged">
            <i class="fa fa-box" />
        </div>

        <div class="scrollarea">
            <table class="table files" v-if="files && files.length">
                <thead>
                    <tr>
                        <th class="text-bold text-left"> {{ $t('common.name') }} </th>
                        <th style="width: 40px" />
                        <th class="text-bold text-right"> {{ $t('common.size') }} </th>
                        <th style="width: 40px" />
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="f in files">
                        <td class="text-left">{{ $fs.getFileName(f) }} </td>
                        <td></td>
                        <td class="text-right">{{ sizes[f] || 'n/a' }} </td>
                        <td></td>
                    </tr>
                </tbody>
            </table>
        </div>

        <pre v-if="false">{{ files }}</pre>
    </div>
</div>
</template>

<script>
import { useServerStore } from '@/store'

export default {
    name: 'DragAndDrop',

    data(){ return {
        sizes: {},
    }},

    props: {
        files: {}
    },

    watch: {
        files: {
            immediate: true,
            handler(files){
                this.loadSizes(files)
            }
        }
    },

    computed: {
        serverStore(){ return useServerStore() },
        draggedFiles(){ return this.serverStore.draggedFiles },
        isDragged(){
            return this.files && this.files.length
        },
        title(){
            if( this.isDragged )
                return this.$t('dragAndDrop.selectFilesToAdd')

            return this.$t('dragAndDrop.dragAndDropFiles')
        },
    },

    methods: {
        async loadSizes(files = []){
            const list = Array.isArray(files) ? files : []
            const entries = await Promise.all(
                list.map(async (file) => [file, await this.$fs.getFileSize(file)])
            )
            this.sizes = Object.fromEntries(entries)
        },

        async addFiles(){
            if( !this.files || !this.files.length ) return

            await this.serverStore.addDraggedPaths(this.files)
            this.$root.serverTab = 'dragged'
            this.$emit('close')
        },
    }
}
</script>

<style lang="scss" scoped>
.main_drag_and_drop_overlay {
    position: fixed; z-index: 20;
    top: 0px; left: 0px; right: 0px; bottom: 0px;

    height: 100%;
    width: 100%;
    display: flex;
    justify-content: center;
    align-items: center;
    text-align: center;
    color: white;

    padding: 50px;
    background: rgba(0,0,0,.8);

    .close {
        position: absolute; z-index: 25;
        top: 100px; right: 200px;
        display: block;
    }

    .inner {
        .big {
            font-size: 38px;
            font-weight: 100;
        }

        .space {
            margin-top: 10px;
        }

        .icon {
            font-size: 80px;
            margin-top: 30px;
        }
    }

    .table {
        width: 100%;
    }

    .scrollarea {
        height: auto;
        min-width: 1000px;
        max-height: calc(100vh - 300px);
        overflow-y: scroll;
    }

}

</style>
