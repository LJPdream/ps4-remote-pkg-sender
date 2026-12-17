import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

export const api = {
  invoke,
  listen,

  // config
  configLoad: () => invoke('config_load'),
  configSave: (config) => invoke('config_save', { config }),

  // library / files
  scanLibrary: ({ basePath, scanSubdir, readSfo, shouldPrefix }) =>
    invoke('scan_library', { basePath, scanSubdir, readSfo, shouldPrefix }),
  createItemFromDraggedFile: (path, readSfo) =>
    invoke('create_item_from_dragged_file', { path, readSfo }),
  createItemFromUrl: (name, url, cusa) => invoke('create_item_from_url', { name, url, cusa }),
  getItemSfo: (path) => invoke('get_item_sfo', { path }),
  listNetworkInterfaces: () => invoke('list_network_interfaces'),
  getFileSize: (path) => invoke('get_file_size', { path }),
  platformInfo: () => invoke('platform_info'),

  // server
  serverStart: (ip, port) => invoke('server_start', { ip, port }),
  serverStop: () => invoke('server_stop'),
  serverRestart: (ip, port) => invoke('server_restart', { ip, port }),
  serverStatus: () => invoke('server_status'),
  serverSetBaseFiles: (files) => invoke('server_set_base_files', { files }),
  serverSetDraggedFiles: (files) => invoke('server_set_dragged_files', { files }),
  serverRefreshLists: () => invoke('server_refresh_lists'),
  serverAddDraggedPaths: (paths) => invoke('server_add_dragged_paths', { paths }),
  expandDroppedPaths: (paths) => invoke('expand_dropped_paths', { paths }),
  checkHeartbeat: () => invoke('check_heartbeat'),

  // queue
  queueGetState: () => invoke('queue_get_state'),
  queueAdd: (file) => invoke('queue_add', { file }),
  queueRemove: (file) => invoke('queue_remove', { file }),
  queueStart: (file) => invoke('queue_start', { file }),
  queuePause: (file) => invoke('queue_pause', { file }),
  queueStop: (file) => invoke('queue_stop', { file }),
  queueResume: (file) => invoke('queue_resume', { file }),
  queueUnregister: (file) => invoke('queue_unregister', { file }),
  queueIsInstalled: (file) => invoke('queue_is_installed', { file }),
  queueFind: (file) => invoke('queue_find', { file }),
  queueFetchTaskInfo: (file) => invoke('queue_fetch_task_info', { file }),
  queueResetAll: () => invoke('queue_reset_all'),
  queueResetInstalled: () => invoke('queue_reset_installed'),
  queueClearFinished: () => invoke('queue_clear_finished'),
  queueSetScanner: (enabled) => invoke('queue_set_scanner', { enabled }),
  queueScannerNext: () => invoke('queue_scanner_next'),

  // devices
  ps4Check: () => invoke('ps4_check'),
  ps4IsInstalled: (cusa) => invoke('ps4_is_installed', { cusa }),
  ps5Check: () => invoke('ps5_check'),
  ps5Install: (url) => invoke('ps5_install', { url }),
  goldhenCheck: () => invoke('goldhen_check'),
  goldhenInstall: (item) => invoke('goldhen_install', { item }),

  // external services
  hbStoreList: (params) => invoke('hb_store_list', params),
  checkLatestRelease: () => invoke('check_latest_release'),

  // desktop shell
  selectDirectory: () => invoke('select_directory'),
  openExternal: (url) => invoke('open_external', { url }),
  openDownloadWindow: (url) => invoke('open_download_window', { url }),
  downloadDirect: (url) => invoke('download_direct', { url }),
  notify: (title, body) => invoke('notify', { title, body }),
  windowControl: (action, targetWindow) => invoke('window_control', { action, window: targetWindow }),
  showWindow: (label) => invoke('show_window', { label }),
  quitApp: () => invoke('quit_app'),
  ps4Log: (payload) => invoke('ps4_log', payload),

  onEvent: (name, handler) => listen(name, (event) => handler(event.payload)),
}

export default api
