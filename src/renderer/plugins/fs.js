import Vue from 'vue'
import fs from 'fs'
import { promises as fs_ } from 'fs'
import path from 'path'
import store from './../store'
import scanLib from '../../shared/scan-library.js'

const getFiles = scanLib.getFiles

let o = {

    async getFilesFromBasePath(folder='', scan_subdir=false){
        if(!folder){
            console.log("::fs | No base_path given for the server.")
            return []
        }

        console.log("Loading Files from Subdirectory", scan_subdir)
        console.log("Loading Directory files in ", folder)

        // Directory walk, SFO parsing and caching live in src/shared/scan-library.js:
        // async fs, bounded concurrency, one fd per PKG, SFO cache by mtime+size.
        let files = await scanLib.scanPkgDirectory(folder, {
            scanSubdir: scan_subdir,
            readSFOHeader: store.getters['app/getReadSFOHeader'],
            shouldPrefix: store.getters['app/getPrefixFullPath'],
        })

        console.log("Found files " + files.length)

        return files
    },

    getFiles,

    getFileName(p=null){
        if( !p ) return 'n/a'

        return path.basename(p)
    },

    getFileSize(p=null, d=2, returnBytes=false){
        if( !p ) return 'n/a'

        let stats = fs.statSync(p)
        if( stats && stats.size )
            return returnBytes ? stats.size : this.formatBytes(stats.size, d)

        return 'n/a'
    },

    walk(folder){
        console.log("Walking Directory", folder)
        const files = fs.readdirSync(folder);
        files
              .forEach((file) => {
                  let filePath = path.join(folder, file);
                  let fullPath = path.resolve(folder, file)
                  let isDir    = fs.lstatSync(filePath).isDirectory()

                  console.log(fullPath, filePath)

                  if(isDir){
                    console.log("Found directory", fullPath)
                    this.walk(fullPath);
                  }
                  else {
                    if(this.isPKG(file))
                      this.createItem(file, fullPath);
                  }
              });

        return files
    },

    isFile: scanLib.isFile,

    isPKG: scanLib.isPKG,

    async createItem(item, folder=''){
        return scanLib.createItem(item, folder, {
            readSFOHeader: store.getters['app/getReadSFOHeader'],
            shouldPrefix: store.getters['app/getPrefixFullPath'],
        })
    },

    createItemFromHBLegacy(item, root=''){
        let fullPath = root + 'dl.php?tid=' + item.id
        let patchedFilename = item.name.replace(/[^a-zA-Z0-9-_.]/g, '')
        let fileName = item.name + ' (version '+item.version+')'
        let size = item.Size ? item.Size.replace('s', '') : 'n/a'

        return {
            name: item.name,
            status: 'remote',
            percentage: 0,
            rest: 0,
            task: '',
            ext: 'remote', // path.extname(item),
            path: fullPath,
            url: fullPath,
            type: 'remote',
            cusa: item.id,
            isFile: true,
            patchedFilename,
            sizeInBytes: size, // stats.size,
            size: size,
            logs: [],
            // stats,
            data: item
        }
    },

    createItemFromHBRefactored(item, root=''){
        let patchedFilename = item.name.replace(/[^a-zA-Z0-9-_.]/g, '')
        let size = item.size ? this.formatBytes(item.size) : 'n/a'
        // patch file url to stream
        // let filePath = item.file.replace('attachments/', 'attachments/stream/')
        let filePath = item.file ? item.file.replace('https', 'http') : item.file

        // file url if we have missing ps4 default pacakage but file_ps5 given instead
        // so fallback to file_ps5 if file is empty
        if( !item.file && item.file_ps5){
            filePath = item.file_ps5 ? item.file_ps5.replace('https', 'http') : item.file_ps5
        }

        // if we have ps5 selected enforce ps5 file
        if( store.getters['app/isPS5'] && item.file_ps5 ){
            filePath = item.file_ps5 ? item.file_ps5.replace('https', 'http') : item.file_ps5
        }

        return {
            name: item.name,
            status: 'remote',
            percentage: 0,
            rest: 0,
            task: '',
            ext: 'pkg', // path.extname(item),
            path: filePath,
            url: filePath,
            type: item.type,
            cusa: item.cusa,
            isFile: true,
            patchedFilename,
            sizeInBytes: size, // stats.size,
            size: size,
            logs: [],
            // stats,
            data: item
        }
    },

    createItemFromURL(item){
        let patchedFilename = item.name.replace(/[^a-zA-Z0-9-_.]/g, '')
        let fullPath = item.url
        let size = 'n/a'

        return {
            name: item.name,
            status: 'url',
            percentage: 0,
            rest: 0,
            task: '',
            ext: 'remote', // path.extname(item),
            path: fullPath,
            url: fullPath,
            type: 'remote',
            cusa: item.cusa,
            isFile: true,
            patchedFilename,
            sizeInBytes: size, // stats.size,
            size: size,
            logs: [],
            // stats,
        }
    },

    async createItemFromDraggedFile(draggedFilePath){
        const readSFOHeader = store.getters['app/getReadSFOHeader']

        let name            = path.basename(draggedFilePath)
        let patchedFilename = name.replace(/[^a-zA-Z0-9-_.]/g, '')
        let stats           = await fs_.stat(draggedFilePath)
        let size            = stats.size
        let searchCUSA      = name.match(/(CUSA\d{5})/i)
        let cusa            = searchCUSA ? searchCUSA[0].toUpperCase() : ''

        let sfo = { readSFOHeader }

        if( readSFOHeader ){
            try {
                sfo = await scanLib.readSfoCached(draggedFilePath, stats)
                cusa = sfo.TITLE_ID
            }
            catch(e){
                console.error('Error in PKG Extraction: ' + e)
            }
        }

        return {
            name,
            status: 'Dragged',
            percentage: 0,
            rest: 0,
            task: '',
            ext: path.extname(draggedFilePath),
            path: draggedFilePath,
            url: null,
            type: 'dragged',
            cusa,
            isFile: true,
            patchedFilename,
            sizeInBytes: size,
            size: this.formatBytes(size, 2),
            logs: [],
            sfo,
            image: null,
            // stats,
        }
    },

    async getItemSFO(item, keys=[]){
        let sfo = { readSFOHeader: true }

        try {
            const stats = await fs_.stat(item)
            const parsed = await scanLib.readSfoCached(item, stats)
            scanLib.SFO_KEYS.forEach( x => sfo[x] = parsed[x] )
        }
        catch (e){
            console.error(e)
            return sfo
        }

        return sfo
    },

    formatBytes: scanLib.formatBytes,

}

Vue.prototype.$fs = o

export default o
