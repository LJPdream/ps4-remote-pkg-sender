<template>
<div class='hb_store'>


  <el-row style="margin-bottom: 20px;" class="top">
    <el-col :span="16">
        <h2 style="margin:0; line-height: 32px;" v-if="false">{{ $t('hbStore.refactoredTitle') }}</h2>

        <el-button-group style="margin-right: auto; margin-left: 10px;">
            <el-button size="small" :type="isCategory('all')" @click="setCategory('all')"> {{ $t('hbStore.all') }} </el-button>
            <el-button size="small" :type="isCategory('media')" @click="setCategory('media')"> {{ $t('hbStore.multimedia') }} </el-button>
            <el-button size="small" :type="isCategory('game')" @click="setCategory('game')"> {{ $t('hbStore.hbGame') }} </el-button>
            <el-button size="small" :type="isCategory('utility')" @click="setCategory('utility')"> {{ $t('hbStore.utility') }} </el-button>
            <el-button size="small" :type="isCategory('emulator')" @click="setCategory('emulator')"> {{ $t('hbStore.emulator') }} </el-button>
        </el-button-group>
    </el-col>
    <el-col :span="8">
        <div style="display: flex; ">
            <el-button-group style="margin-right: 10px; margin-left: auto;">
                <el-button size="small" :type="isOrder('')" @click="setOrder('')"> {{ $t('hbStore.sortAz') }} </el-button>
                <el-button size="small" :type="isOrder('created_at')" @click="setOrder('created_at')"> {{ $t('hbStore.latest') }} </el-button>
                <el-button size="small" :type="isOrder('downloads')" @click="setOrder('downloads')"> {{ $t('hbStore.popular') }} </el-button>
            </el-button-group>

            <el-input v-model="search" size="small" :placeholder="$t('common.search')" style="width: 200px">
                <template #prefix><i class="fas fa-search" /></template>
            </el-input>
        </div>
    </el-col>
  </el-row>


  <div v-if="view == 'table'">
      <el-table :data="packages" class="file">
          <el-table-column type="expand">
              <template #default="scope">
                  <el-tag size="small" type="info" style="margin-bottom: 5px"> {{ $t('hbStore.reviewStars', { value: scope.row.data.average_rating }) }} </el-tag>
                  <el-tag size="small" type="info" style="margin-bottom: 5px"> {{ $t('hbStore.author', { value: scope.row.data.author }) }} </el-tag>
                  <el-tag size="small" type="info" style="margin-bottom: 5px" :type="$helper.getAppStoreType(scope.row.data.type)"> {{ $t('hbStore.type', { value: scope.row.data.type }) }} </el-tag>
                  <el-tag size="small" type="info" style="margin-bottom: 5px"> {{ $t('hbStore.pv', { value: scope.row.data.pv.join(', ') }) }} </el-tag>
                  <el-tag size="small" type="info" style="margin-bottom: 5px"> {{ $t('hbStore.releaseDate', { value: scope.row.data.released_at }) }} </el-tag>
                  <br>

                  <el-tag size="small" type="info" style="margin-bottom: 5px"> {{ $t('hbStore.name', { value: scope.row.data.name }) }} </el-tag> <br>
                  <div class="el-tag el-tag--info el-tag--small" style="height: auto; margin-bottom: 5px;">
                      <div style='display: flex;'>
                          <div style="margin-right: 10px; ">{{ $t('hbStore.description') }} </div>
                          <div>
                              <div v-for="(desc,i) in scope.row.data.description" :key="'desc_' + i">{{ desc }}</div>
                          </div>
                      </div>
                  </div>
                  <br>

                  <el-tag size="small" type="info" style="margin-bottom: 5px"> {{ $t('hbStore.url', { value: scope.row.url }) }} </el-tag> <br>
                  <pre v-if="debug">{{ scope.row }}</pre>
              </template>
          </el-table-column>

          <el-table-column :label="$t('common.cover')" width="100">
              <template #default="scope">
                  <div class='image' :style="{ backgroundImage: 'url('+scope.row.data.image+')' }" />
              </template>
          </el-table-column>

          <el-table-column prop="name" :label="$t('common.name')">
              <template #default="scope">
                  {{ scope.row.name }} <small>{{ $t('hbStore.version', { version: scope.row.data.version }) }}</small>
                  <el-tag size="small" :type="$helper.getAppStoreType(scope.row.data.type)" style="margin-left: 10px; margin-bottom: 3px;">{{ scope.row.data.type }}</el-tag>
                  <el-tag size="small" style="margin-left: 10px; margin-bottom: 3px; cursor: pointer;" v-if="scope.row.data.file_ps5" @click="check(scope.row.data.file_ps5)"> {{ $t('hbStore.downloadPs5Version') }} </el-tag>
                  <br>
                  <el-divider style="margin: 3px 0px" v-if="false" />
                  <div v-for="(desc,i) in scope.row.data.description" :key="'desc_' + i" class="text-darken">{{ desc }}</div>
              </template>
          </el-table-column>

          <el-table-column prop="cusa" :label="$t('common.titleId')" width="110" align="center">
              <template #default="scope">
                  <small style="font-size:12px">{{ scope.row.cusa }}</small>
              </template>
          </el-table-column>

          <el-table-column prop="status" :label="$t('common.type')" width="120" align="center">
            <template #default="scope">
                <el-tag size="small" plain :type="$helper.getFileStatus(scope.row.status)">{{ scope.row.status }}</el-tag>
            </template>
          </el-table-column>

          <el-table-column prop="size" :label="$t('common.size')" width="120" align="right">
            <template #default="scope">
                <el-tag size="small" plain :type="$helper.getFileSizeType(scope.row.size)">{{ scope.row.size }}</el-tag>
            </template>
          </el-table-column>

          <el-table-column :label="$t('common.operation')" width="150" align="right">
              <template #default="scope">
                  <el-button circle size="small" @click="removeFromQueue(scope.row)" v-if="scope.row.status == 'in queue'"> <i class="fa fa-minus" /> </el-button>
                  <el-button circle size="small" @click="addToQueue(scope.row)" v-if="scope.row.status != 'in queue'"> <i class="fa fa-plus" /> </el-button>
                  <el-button circle size="small" @click="check(scope.row.url)"> <i class="fa fa-cloud-download-alt" /> </el-button>
                  <el-button circle size="small" @click="isInstalled(scope.row)"> <i class="fab fa-playstation" /> </el-button>
              </template>
          </el-table-column>
      </el-table>

      <el-pagination layout="prev, pager, next" background
                  v-model:current-page="page" :total="total"
                  :page-size="perPage" />
  </div>

  <el-row :gutter="20" v-if="view == 'box'">
      <el-col :span="4" v-for="(file,i) in packages" :key="'_package_'+i">
        <div class='file border'>
            <div class='title'>{{ file.name }} </div>
            <div class='image' :style="{ backgroundImage: 'url('+file.data.image+')' }" />
        </div>
      </el-col>
  </el-row>


  <DownloadItem ref="DownloadItem" />

  <template v-if="debug">
      <pre>{{ packages }}</pre>
      <pre>{{ items }}</pre>
      <pre>{{ config }}</pre>
  </template>

</div>
</template>

<script>
import { api } from '@/api'
import { useAppStore, useQueueStore, useServerStore } from '@/store'
import DownloadItem from '@/components/DownloadItem.vue'

export default {
    name: 'HBStoreRefactored',

    components: {
        DownloadItem,
    },

    data(){ return {
        debug: false,
        view: 'table',
        page: 1,
        perPage: 15,
        search: '',
        searchTimer: null,
        items: [],
        totalItems: null,

        params: {
            category: 'all',
            orderBy: 'created_at',
        },
    }},

    watch: {
        page(p){
            this.load(p)
        },
        search(){
            if( this.searchTimer )
                clearTimeout(this.searchTimer)

            this.searchTimer = setTimeout(() => {
                this.searchTimer = null
                this.load(this.page)
            }, 500)
        },
        params: {
            deep: true,
            handler(){
                this.load(this.page)
            }
        },
    },

    computed: {
        appStore(){ return useAppStore() },
        queueStore(){ return useQueueStore() },
        serverStore(){ return useServerStore() },
        config(){ return this.appStore.config },
        packages(){
            return (this.items || []).map( item => {
                let fileInQueue = this.queueStore.isInQueue(item)
                if(fileInQueue)
                  item.status = fileInQueue.status

                return item
            })
        },
        total(){
            if( typeof this.totalItems === 'number' )
                return this.totalItems

            const count = this.items ? this.items.length : 0
            if( count === 0 )
                return this.page > 1 ? this.page * this.perPage : 1

            return (this.page - 1) * this.perPage + count + (count >= this.perPage ? 1 : 0)
        }
    },

    mounted(){
        this.load()
    },

    beforeUnmount(){
        if( this.searchTimer )
            clearTimeout(this.searchTimer)
    },

    methods: {
        async load(page=1){
            const root = this.config.useHBMode === 'custom'
                ? this.config.useHBCustomRoot
                : this.config.useHBRoot

            try {
                const result = await api.hbStoreList({
                    root,
                    page,
                    perPage: this.perPage,
                    search: this.search,
                    category: this.params.category,
                    orderBy: this.params.orderBy,
                    isPs5: this.appStore.isPS5,
                })

                const items = Array.isArray(result)
                    ? result
                    : (result && Array.isArray(result.items)
                        ? result.items
                        : (result && result.items && result.items.data) || (result && result.data) || [])

                this.items = Array.isArray(items) ? items : []

                if( !Array.isArray(result) && result && typeof result === 'object' )
                    this.totalItems = typeof result.total === 'number'
                        ? result.total
                        : (result.items && typeof result.items.total === 'number' ? result.items.total : null)
                else
                    this.totalItems = null
            }
            catch(e){
                console.log(e)
                const message = String((e && e.message) || e)
                if( /challenge|cloudflare/i.test(message) ){
                    this.$message({ type: 'warning', message })
                }
                this.items = []
                this.totalItems = null
            }
        },

        async addToQueue(file){
            let find = this.queueStore.isInQueue(file)

            if(!find){
                file.status = 'in queue'
                await this.queueStore.addToQueue(file)
                await this.serverStore.updateRoutes()
                this.$root.track({ name: 'addToQueue', data: { name: 'Added to Queue', value: file.name } })
            }
            else{
                if(file.status == 'remote')
                  file.status = 'in queue'

                this.$message({
                    message: this.$t('hbStore.alreadyInQueue', { name: file.name }),
                    type: 'warning'
                })
            }
        },

        async removeFromQueue(file){
            if(file.status == 'in queue'){
                await this.queueStore.removeFromQueue(file)
                await this.serverStore.updateRoutes()
            }
            else {
                this.$message({
                    message: this.$t('hbStore.cannotRemove', { name: file.name }),
                    type: 'warning'
                })
            }
        },

        isInstalled(file){
            if( this.appStore.isPS5 )
                return this.$message({ message: this.$t('hbStore.isInstalledNotImplemented'), type: "info" })

            this.$ps4.isInstalled(file)
                    .then( ({ data }) => {
                        if(data.exists == true)
                          file.status = 'installed'

                        let { exists, size, type } = data
                        this.$message({ message: data.message, type: data.type })
                    })
                    .catch( e => {
                        console.log(e)
                    })
        },

        check(url){
            this.$root.openWithAutoclose(url)
        },

        hasPS5Support(item){

        },

        setCategory(c){
            this.params.category = c
        },

        setOrder(o){
            this.params.orderBy = o
        },

        isCategory(c){
            return this.params.category == c ? 'info' : ''
        },

        isOrder(o){
            return this.params.orderBy == o ? 'info' : ''
        },

    },
}
</script>
