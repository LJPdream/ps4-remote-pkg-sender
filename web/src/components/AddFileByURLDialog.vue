<template>
<el-dialog :title="$t('addFileByUrl.title')" v-model="show">

    <el-form :inline="true" label-width="150px" label-position="left">
        <el-form-item :label="$t('addFileByUrl.name')">
          <el-input size="small" v-model="form.name" autocomplete="off"></el-input>
        </el-form-item>

        <el-form-item :label="$t('addFileByUrl.cusa')">
          <el-input size="small" v-model="form.cusa" autocomplete="off"></el-input>
        </el-form-item>

        <el-form-item :label="$t('addFileByUrl.url')">
          <el-input size="small" v-model="form.url" autocomplete="off"></el-input>
        </el-form-item>

        <el-form-item :label="$t('addFileByUrl.type')">
          <el-select size="small" v-model="form.region" :placeholder="$t('addFileByUrl.type')">
            <el-option :label="$t('addFileByUrl.game')" value="game"></el-option>
            <el-option :label="$t('addFileByUrl.update')" value="update"></el-option>
            <el-option :label="$t('addFileByUrl.patch')" value="patch"></el-option>
            <el-option :label="$t('addFileByUrl.dlc')" value="dlc"></el-option>
            <el-option :label="$t('addFileByUrl.backport')" value="bp"></el-option>
            <el-option :label="$t('addFileByUrl.backport505')" value="bp505"></el-option>
            <el-option :label="$t('addFileByUrl.backport672')" value="bp672"></el-option>
            <el-option :label="$t('addFileByUrl.backport8xx')" value="bp8xx"></el-option>
          </el-select>
        </el-form-item>
    </el-form>

    <template #footer>
      <span class="dialog-footer">
        <el-button size="small" @click="hide">{{ $t('addFileByUrl.cancel') }}</el-button>
        <el-button size="small" type="primary" @click="add">{{ $t('addFileByUrl.add') }}</el-button>
      </span>
    </template>

</el-dialog>
</template>

<script>
import { useQueueStore, useServerStore } from '@/store'

export default {
    name: 'AddFileByURLDialog',

    data(){ return {
        show: false,
        form: {
            name: '',
            url: '',
            cusa: '',
        }
    }},

    computed: {
        queueStore(){ return useQueueStore() },
        serverStore(){ return useServerStore() },
    },

    methods: {
        open(){ this.show = true },
        hide(){ this.show = false },
        toggle(){ this.show = !this.show },
        async add(){
            // http://hb_store.test/cdn/stream.php?file=NPXX33392.pkg
            let file = await this.$fs.createItemFromURL(this.form)

            let find = this.queueStore.isInQueue(file)

            if(!find){
                file.status = 'in queue'
                await this.queueStore.addToQueue(file)
                await this.serverStore.updateRoutes()
                this.$root.track({ name: 'addToQueue', data: { name: 'Added to Queue', value: file.name } })
            }
            else {
                if(file.status == 'serving')
                  file.status = 'in queue'

                this.$message({
                    message: this.$t('addFileByUrl.alreadyInQueue', { name: file.name }),
                    type: 'warning'
                })
            }
        }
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
</style>
