<template>
<el-dialog :title="$t('latestVersionInfo.title')" v-model="show">

    {{ $t('latestVersionInfo.currentVersion', { current: current }) }} <br>
    {{ $t('latestVersionInfo.latestVersion', { version: version }) }} <br>
    <br>

    <el-tag type="info" v-if="compare >= 0"> <i class="fa fa-check mr-md" />
        {{ $t('latestVersionInfo.alreadyLatest') }}
    </el-tag>
    <el-tag type="success" class="cursor-pointer" v-if="compare == -1" @click="goToLatestRelease"> <i class="fa fa-download mr-md" />
        {{ $t('latestVersionInfo.newAvailable') }}
    </el-tag>

    <div v-if="compare == -1">
        <table class="el-table el-table--fit el-table--enable-row-hover el-table--enable-row-transition" style="margin-top: 20px;">
            <thead>
              <tr>
                  <td class="el-table__cell">{{ $t('latestVersionInfo.name') }}</td>
                  <td class="el-table__cell text-right">{{ $t('latestVersionInfo.size') }}</td>
                  <td class="el-table__cell text-center" style="width: 50px">{{ $t('latestVersionInfo.dl') }}</td>
              </tr>
            </thead>
            <tbody>
              <tr class="el-table__row" v-for="(asset,i) in assets" :key="i">
                  <td class="el-table__cell">{{ asset.name }}</td>
                  <td class="el-table__cell text-right">{{ $helper.formatBytes(asset.size) }}</td>
                  <td class="el-table__cell text-center">
                      <el-button circle @click="$root.openWithAutoclose(asset.browser_download_url)"> <i class="fa fa-download" /> </el-button>
                  </td>
              </tr>
            </tbody>
        </table>
    </div>

    <template #footer>
        <span class="dialog-footer">
            <el-button size="small" @click="hide">{{ $t('latestVersionInfo.ok') }}</el-button>
        </span>
    </template>

</el-dialog>
</template>

<script>
export default {
    name: 'LatestVersionInfo',

    data(){ return {
        show: false,
        item: null,
        current: 'n/a',
        version: 'n/a',
        compare: 0,
    }},

    computed:{
        assets(){
            if(!this.item) return []

            return this.item.assets
        }
    },

    methods: {
        open(item, version='n/a'){
            this.show = true
            this.item = item
            this.version = version

            this.current = this.$root.versions.app
            this.version = this.$git.getVersion(item)
            this.compare = this.$git.compareVersion(this.current, this.version) // -1 new version available
        },
        hide(){
            this.show = false
            this.item = null
            this.version = 'n/a'
            this.compare = 0
        },
        toggle(){ this.show = !this.show },

        goToLatestRelease(){
            if(!this.item) return

            this.$root.open(this.item.html_url)
        },


    }
}
</script>

<style lang="scss" scoped>
.el-dialog {
    width: 550px;
}

.el-dialog__body {
    padding: 0 20px;
}

.el-form-item {
    margin-bottom: 10px;
}

.el-table__cell {
  padding: 8px 12px;
}
</style>
