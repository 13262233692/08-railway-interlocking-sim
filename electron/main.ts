import { app, BrowserWindow, ipcMain } from 'electron'
import { join } from 'path'
import { format } from 'url'
import { existsSync } from 'fs'

let mainWindow: BrowserWindow | null = null

let nativeModule: any = null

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
    mainWindow = null
  })
}

app.whenReady().then(() => {
  createWindow()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createWindow()
    }
  })
})

app.on('window-all-closed', () => {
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
    return { success: true, data: parseResult(result) }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:get-state', async () => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    const result = native.get_state()
    return { success: true, data: parseResult(result) }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})

ipcMain.handle('interlocking:set-route', async (_event, startSignal: string, endSignal: string) => {
  try {
    const native = loadNativeModule()
    if (!native) {
      return { success: false, error: '未找到 Rust 核心模块，请先编译 rust-core' }
    }
    const result = native.set_route(startSignal, endSignal)
    return { success: true, data: parseResult(result) }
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
    const result = native.cancel_route(startSignal)
    return { success: true, data: parseResult(result) }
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
    const result = native.throw_switch(switchId, position)
    return { success: true, data: parseResult(result) }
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
    const result = native.occupy_track(trackId)
    return { success: true, data: parseResult(result) }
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
    const result = native.clear_track(trackId)
    return { success: true, data: parseResult(result) }
  } catch (error: any) {
    return { success: false, error: error.message }
  }
})
