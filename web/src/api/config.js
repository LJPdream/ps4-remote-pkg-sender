// Conversion between the Rust `AppConfig` DTO (camelCase) and the legacy
// snake_case shapes the existing Vue components bind to.

export function defaultConfig() {
  return {
    lang: 'en',
    style: 'light',
    titleBar: 'default',
    useHB: false,
    useHBMode: 'refactored',
    useHBRoot: 'http://api.pkg-zone.com/',
    useHBCustomRoot: '',
    showConfigObject: false,
    enableExternalLinks: false,
    enableSystemNotifications: false,
  }
}

export function defaultServer() {
  return {
    ip: '',
    port: '8337',
    app: 'express',
    base_path: '',
    auto_scan_on_startup: true,
    scan_subdir: false,
    prependFullPath: false,
    enableQueueScanner: false,
    readSFOHeader: false,
  }
}

export function defaultPs4() {
  return {
    ip: '',
    app: 'rpi',
    name: '',
    port: 12800,
    port_rpi: 12800,
    port_rpiOOP: 12800,
    port_ftp: 2121,
    port_etahen: 9090,
    port_goldhen: 9090,
    timeout: 2500,
    update: 2200,
  }
}

export function fromRustConfig(dto = {}) {
  const server = dto.server || {}
  const ps4 = dto.ps4 || {}
  return {
    config: {
      lang: dto.lang ?? 'en',
      style: dto.style ?? 'light',
      titleBar: dto.titleBar ?? 'default',
      useHB: !!dto.useHB,
      useHBMode: dto.useHBMode ?? 'refactored',
      useHBRoot: dto.useHBRoot ?? 'http://api.pkg-zone.com/',
      useHBCustomRoot: dto.useHBCustomRoot ?? '',
      showConfigObject: !!dto.showConfigObject,
      enableExternalLinks: !!dto.enableExternalLinks,
      enableSystemNotifications: !!dto.enableSystemNotifications,
    },
    serial: dto.serial ?? null,
    server: {
      ip: server.ip ?? '',
      port: String(server.port ?? 8337),
      app: 'express',
      base_path: server.basePath ?? '',
      auto_scan_on_startup: server.autoScanOnStartup ?? true,
      scan_subdir: server.scanSubdir ?? false,
      prependFullPath: server.prependFullPath ?? false,
      enableQueueScanner: server.enableQueueScanner ?? false,
      readSFOHeader: server.readSFOHeader ?? false,
    },
    ps4: {
      ip: ps4.ip ?? '',
      app: ps4.app ?? 'rpi',
      name: ps4.name ?? '',
      port: ps4.port ?? 12800,
      port_rpi: ps4.portRpi ?? 12800,
      port_rpiOOP: ps4.portRpiOop ?? 12800,
      port_ftp: ps4.portFtp ?? 2121,
      port_etahen: ps4.portEtahen ?? 9090,
      port_goldhen: ps4.portGoldhen ?? 9090,
      timeout: ps4.timeout ?? 2500,
      update: ps4.update ?? 2200,
    },
  }
}

export function toRustConfig(state) {
  const cfg = state.config || {}
  const server = state.server || {}
  const ps4 = state.ps4 || {}
  return {
    lang: cfg.lang ?? 'en',
    style: cfg.style ?? 'light',
    titleBar: cfg.titleBar ?? 'default',
    useHB: !!cfg.useHB,
    useHBMode: cfg.useHBMode ?? 'refactored',
    useHBRoot: cfg.useHBRoot ?? 'http://api.pkg-zone.com/',
    useHBCustomRoot: cfg.useHBCustomRoot ?? '',
    showConfigObject: !!cfg.showConfigObject,
    enableExternalLinks: !!cfg.enableExternalLinks,
    enableSystemNotifications: !!cfg.enableSystemNotifications,
    serial: state.serial ?? null,
    server: {
      ip: server.ip ?? '',
      port: parseInt(String(server.port), 10) || 8337,
      basePath: server.base_path ?? '',
      autoScanOnStartup: server.auto_scan_on_startup ?? true,
      scanSubdir: !!server.scan_subdir,
      prependFullPath: !!server.prependFullPath,
      enableQueueScanner: !!server.enableQueueScanner,
      readSFOHeader: !!server.readSFOHeader,
    },
    ps4: {
      ip: ps4.ip ?? '',
      app: ps4.app ?? 'rpi',
      name: ps4.name ?? '',
      port: parseInt(String(ps4.port), 10) || 12800,
      portRpi: parseInt(String(ps4.port_rpi), 10) || 12800,
      portRpiOop: parseInt(String(ps4.port_rpiOOP), 10) || 12800,
      portFtp: parseInt(String(ps4.port_ftp), 10) || 2121,
      portEtahen: parseInt(String(ps4.port_etahen), 10) || 9090,
      portGoldhen: parseInt(String(ps4.port_goldhen), 10) || 9090,
      timeout: parseInt(String(ps4.timeout), 10) || 2500,
      update: parseInt(String(ps4.update), 10) || 2200,
    },
  }
}
