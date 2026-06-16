import { contextBridge, ipcRenderer } from 'electron'

export interface InterlockingAPI {
  loadStation: (stationName: string) => Promise<{ success: boolean; data?: any; error?: string }>
  getSharedBuffer: () => Promise<SharedArrayBuffer | null>
  getIdMap: () => Promise<ArrayBuffer | null>
  setRoute: (startSignal: string, endSignal: string) => Promise<{ success: boolean; error?: string }>
  cancelRoute: (startSignal: string) => Promise<{ success: boolean; error?: string }>
  throwSwitch: (switchId: string, position: string) => Promise<{ success: boolean; error?: string }>
  occupyTrack: (trackId: string) => Promise<{ success: boolean; error?: string }>
  clearTrack: (trackId: string) => Promise<{ success: boolean; error?: string }>
  onSharedBuffer: (callback: (buffer: SharedArrayBuffer) => void) => () => void
  onIdMap: (callback: (buffer: ArrayBuffer) => void) => () => void
}

const interlockingAPI: InterlockingAPI = {
  loadStation: (stationName) => ipcRenderer.invoke('interlocking:load-station', stationName),
  getSharedBuffer: () => ipcRenderer.invoke('interlocking:get-shared-buffer'),
  getIdMap: () => ipcRenderer.invoke('interlocking:get-id-map'),
  setRoute: (startSignal, endSignal) => ipcRenderer.invoke('interlocking:set-route', startSignal, endSignal),
  cancelRoute: (startSignal) => ipcRenderer.invoke('interlocking:cancel-route', startSignal),
  throwSwitch: (switchId, position) => ipcRenderer.invoke('interlocking:throw-switch', switchId, position),
  occupyTrack: (trackId) => ipcRenderer.invoke('interlocking:occupy-track', trackId),
  clearTrack: (trackId) => ipcRenderer.invoke('interlocking:clear-track', trackId),
  onSharedBuffer: (callback) => {
    const handler = (_event: any, buffer: SharedArrayBuffer) => callback(buffer)
    ipcRenderer.on('interlocking:shared-buffer', handler)
    return () => ipcRenderer.removeListener('interlocking:shared-buffer', handler)
  },
  onIdMap: (callback) => {
    const handler = (_event: any, buffer: ArrayBuffer) => callback(buffer)
    ipcRenderer.on('interlocking:id-map', handler)
    return () => ipcRenderer.removeListener('interlocking:id-map', handler)
  }
}

contextBridge.exposeInMainWorld('interlockingAPI', interlockingAPI)
