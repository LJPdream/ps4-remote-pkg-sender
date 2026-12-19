<template>
<div>
    {{ $t('filesView.type', { type: type, count: files.length }) }}
    <div style="white-space: pre" v-html="$helper.prettyPrint(files)"></div>
</div>
</template>

<script>
import { useServerStore } from '@/store'

export default {
  name: 'Debug',

  props: {
      type: {
          default: 'server'
      }
  },

  computed: {
      serverStore(){ return useServerStore() },
      draggedFiles(){ return this.serverStore.draggedFiles },
      draggedServingFiles(){ return this.serverStore.draggedServingFiles },
      serverFiles(){ return this.serverStore.serverFiles },
      servingFiles(){ return this.serverStore.servingFiles },
      files(){
          if( this.type == 'server')
            return this.servingFiles

          if( this.type == 'dragged')
            return this.draggedServingFiles

          return {
            info: "No Type selected for Files Component."
          }
      }
  }
}
</script>

<style lang="css" scoped>
</style>
