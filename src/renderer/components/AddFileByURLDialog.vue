<template>
<el-dialog :title="$t('addFileByUrl.title')" :visible.sync="show">

    <el-form :inline="true" label-width="150px" label-position="left">
        <el-form-item :label="$t('addFileByUrl.name')">
          <el-input size="mini" v-model="form.name" autocomplete="off"></el-input>
        </el-form-item>

        <el-form-item :label="$t('addFileByUrl.cusa')">
          <el-input size="mini" v-model="form.cusa" autocomplete="off"></el-input>
        </el-form-item>

        <el-form-item :label="$t('addFileByUrl.url')">
          <el-input size="mini" v-model="form.url" autocomplete="off"></el-input>
        </el-form-item>

        <el-form-item :label="$t('addFileByUrl.type')">
          <el-select size="mini" v-model="form.region" :placeholder="$t('addFileByUrl.type')">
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

    <span slot="footer" class="dialog-footer">
      <el-button size="mini" @click="hide">{{ $t('addFileByUrl.cancel') }}</el-button>
      <el-button size="mini" type="primary" @click="add">{{ $t('addFileByUrl.add') }}</el-button>
    </span>

</el-dialog>
</template>

<script>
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

    methods: {
        open(){ this.show = true },
        hide(){ this.show = false },
        toggle(){ this.show = !this.show },
        add(){
            // http://hb_store.test/cdn/stream.php?file=NPXX33392.pkg
            let file = this.$fs.createItemFromURL(this.form)

            let find = this.$store.getters['queue/isInQueue'](file)

            if(!find){
                file.status = 'in queue'
                this.$store.dispatch('queue/addToQueue', file)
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
