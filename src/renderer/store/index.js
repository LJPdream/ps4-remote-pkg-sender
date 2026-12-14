import Vue from 'vue'
import Vuex from 'vuex'
import pathify from './pathify'

import { createPersistedState, createSharedMutations } from "vuex-electron"
import { ipcRenderer } from 'electron'
import fs from 'fs'
import path from 'path'

Vue.use(Vuex)

// Load store modules dynamically.
const requireContext = require.context('./modules', false, /.*\.js$/)

const modules = requireContext.keys()
    .map(file =>
        [file.replace(/(^.\/)|(\.js$)/g, ''), requireContext(file)]
    )
    .reduce((modules, [name, module]) => {
        if (module.namespaced === undefined) {
        module.namespaced = true
        }

        return { ...modules, [name]: module }
    }, {})

// Electron 14+ removed `remote`, which vuex-electron's electron-store@2 needs
// (electron.remote.app) in the renderer. Without this, createPersistedState
// throws forever in the retry loop below and the app hangs on a white screen.
// Read/write the same vuex.json the main process uses, via the userData path
// supplied by main over IPC. This preserves existing saved configuration.
// NOTE: this module is also imported by the main process, so the renderer-only
// storage setup must be guarded by process.type.
const inRenderer = process.type === 'renderer'
const stateFile = inRenderer
    ? path.join(ipcRenderer.sendSync('get-user-data-path'), 'vuex.json')
    : null

function readStateFile(){
    try {
        return JSON.parse(fs.readFileSync(stateFile, 'utf8'))
    } catch(e){
        return {}
    }
}

const fileStorage = {
    get(key, defaultValue){
        const data = readStateFile()
        return key in data ? data[key] : defaultValue
    },
    set(key, value){
        const data = readStateFile()
        data[key] = value
        fs.writeFileSync(stateFile, JSON.stringify(data, null, '\t'))
    },
    delete(key){
        const data = readStateFile()
        delete data[key]
        fs.writeFileSync(stateFile, JSON.stringify(data, null, '\t'))
    }
}

function createStore(){
    const persistedOptions = {
        throttle: 1000,
        blacklist: [
            'server/addLog',
            'server/routes',
            'server/setStatus',
            'server/setRoutes',
            'server/setServingFiles',
            'server/setDraggedServingFiles'
        ],
        ...(inRenderer ? { storage: fileStorage } : {})
    }

    return new Vuex.Store({
        plugins: [
            pathify.plugin,
            createPersistedState(persistedOptions),
            createSharedMutations()
        ],
        modules
    })
}

let store

while(store === undefined){
    try {
        store = createStore()
        break;
    }
    catch(e){
        // Surface the real error instead of spinning forever on a bad config.
        console.error('Store creation failed:', e)
        throw e
    }
}

export default store
