<template>
<div>

  <div class="route" v-for="(route,i) in routes" :key="i">
      {{ route }}
  </div>

</div>
</template>

<script>
import { useServerStore } from '@/store'

export default {
    name: 'Routes',

    computed: {
        serverStore(){ return useServerStore() },
        routes(){ return this.serverStore.routes },
    },
}
</script>

<style lang="scss" scoped>
.route {
    display: block;
    margin-bottom: 2px;
}
</style>
