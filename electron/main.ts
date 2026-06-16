import { app, BrowserWindow, ipcMain, session } from 'electron'
import { join } from 'path'
import { format } from 'url'
import { existsSync } from 'fs'

let mainWindow: BrowserWindow | null = null
let nativeModule: any = null
let sharedBuffer: SharedArrayBuffer | null = null
let sharedView: Uint8Array | null = null
let pollTimer: ReturnType<typeof setInterval> | null = null
let lastVersion = 0

function loadNativeModule(): any {
  if (nativeModule) return nativeModule

  const candidates = [
    join(__dirname, '../../rust-core/target/release/railway_interlocking.node'),
    join(__dirname, '../../rust-core/target/release/railway_interlocking.dll'),
    join(__dirname, '../../rust-core/target/debug/railway_interlocking.node'),
    join(__dirname, '../../rust-core/target/debug/railway_interlocking.dll'),
    join(process.resourcesPath, 'railway_interlocking.node'),
    join(process.resourcesPath, 'railway_interlocking.dll')
  ]

  const modulePath = candidates.find(p => existsSync(p)) || ''

  if (modulePath) {
    nativeModule = require(modulePath)
  }

  return nativeModule
}

function parseResult(result: any): any {
  if (typeof result === 'string') {
    return JSON.parse(result)
  }
  return result
}

function initSharedBuffer(): boolean {
  const native = loadNativeModule()
  if (!native) return false

  try {
    const bufSize = native.get_buffer_size()
    if (!bufSize || bufSize <= 0) return false

    sharedBuffer = new SharedArrayBuffer(bufSize)
    sharedView = new Uint8Array(sharedBuffer)

    const binaryState = Buffer.from(nativeModule.get_state_binary())
    sharedView.set(binaryState)

    return true
  } catch {
    return false
  }
}

function pollBinaryState() {
  if (!sharedView || !nativeModule) return

  try {
    const currentVersion = nativeModule.get_version()
    if (currentVersion === lastVersion) return

    const binaryState = Buffer.from(nativeModule.get_state_binary())
    sharedView.set(binaryState)
    lastVersion = currentVersion
  } catch {
  }
}

function startPolling() {
  if (pollTimer) return
  pollTimer = setInterval(pollBinaryState, 50)
}

function stopPolling() {
  if (pollTimer) {
    clearInterval(pollTimer)
    pollTimer = null
  }
}

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1400,
    height: 900,
    minWidth: 1024,
    minHeight: 700,
    title: '铁路联锁仿真系统',
    webPreferences: {
      preload: join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false
    }
  })

  if (process.env.NODE_ENV === 'development') {
    mainWindow.loadURL('http://localhost:5173')
    mainWindow.webContents.openDevTools({ mode: 'detach' })
  } else {
    mainWindow.loadURL(
      format({
        pathname: join(__dirname, '../dist/index.html'),
        protocol: 'file:',
        slashes: true
      })
    )
  }

  mainWindow.on('closed', () => {
    stopPolling()
    mainWindow = null
  })
}

app.whenReady().then(() => {
  session.defaultSession.webRequest.onHeadersReceived((details, callback) => {
    callback({
      responseHeaders: {
        ...details.responseHeaders,
        'Cross-Origin-Opener-Policy': ['same-origin'],
        'Cross-Origin-Embedder-Policy': ['require-corp']
      }
    })
  })

  createWindow()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createWindow()
    }
  })
})

app.on('window-all-closed', () => {
  stopPolling()
  if (process.platform !== 'darwin') {
    app.quit()
  }
})

ipcMain.handle('interlocking:load-station', async (_event, stationName: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    const result = native.load_station(stationName)
    const topology = parseResult(result)

    if (initSharedBuffer()) {
      startPolling()
      if (mainWindow && sharedBuffer) {
        mainWindow.webContents.send('interlocking:shared-buffer', sharedBuffer)
      }
      const idMapBinary = Buffer.from(native.get_id_map())
      if (mainWindow) {
        mainWindow.webContents.send('interlocking:id-map', idMapBinary.buffer.slice(idMapBinary.byteOffset, idMapBinary.byteOffset + idMapBinary.byteLength))
      }
    }

    return { success: true, data: topology }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:get-shared-buffer', async () => {
  if (sharedBuffer) {
    return sharedBuffer
  }
  const native = loadNativeModule()
  if (!native) {
    return null
  }
  if (initSharedBuffer()) {
    startPolling()
    return sharedBuffer
  }
  return null
})

ipcMain.handle('interlocking:get-id-map', async () => {
  try {
    const native = loadNativeModule()
    if (!native) return null
    const idMapBinary = Buffer.from(native.get_id_map())
    return idMapBinary.buffer.slice(idMapBinary.byteOffset, idMapBinary.byteOffset + idMapBinary.byteLength)
  } catch {
    return null
  }
})

ipcMain.handle('interlocking:set-route', async (_event, startSignal: string, endSignal: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    native.set_route(startSignal, endSignal)
    return { success: true }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:cancel-route', async (_event, startSignal: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    native.cancel_route(startSignal)
    return { success: true }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:throw-switch', async (_event, switchId: string, position: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    native.throw_switch(switchId, position)
    return { success: true }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:occupy-track', async (_event, trackId: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    native.occupy_track(trackId)
    return { success: true }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:clear-track', async (_event, trackId: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    native.clear_track(trackId)
    return { success: true }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})
