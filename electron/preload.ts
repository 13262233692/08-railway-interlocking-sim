import { contextBridge, ipcRenderer } from 'electron'

export interface InterlockingAPI {
  loadStation: (stationName: string) => Promise<{ success: boolean; data?: any; error?: string }>
  getState: () => Promise<{ success: boolean; data?: any; error?: string }>
  setRoute: (startSignal: string, endSignal: string) => Promise<{ success: boolean; data?: any; error?: string }>
  cancelRoute: (startSignal: string) => Promise<{ success: boolean; data?: any; error?: string }>
  throwSwitch: (switchId: string, position: string) => Promise<{ success: boolean; data?: any; error?: string }>
  occupyTrack: (trackId: string) => Promise<{ success: boolean; data?: any; error?: string }>
  clearTrack: (trackId: string) => Promise<{ success: boolean; data?: any; error?: string }>
}

const interlockingAPI: InterlockingAPI = {
  loadStation: (stationName) => ipcRenderer.invoke('interlocking:load-station', stationName),
  getState: () => ipcRenderer.invoke('interlocking:get-state'),
  setRoute: (startSignal, endSignal) => ipcRenderer.invoke('interlocking:set-route', startSignal, endSignal),
  cancelRoute: (startSignal) => ipcRenderer.invoke('interlocking:cancel-route', startSignal),
  throwSwitch: (switchId, position) => ipcRenderer.invoke('interlocking:throw-switch', switchId, position),
  occupyTrack: (trackId) => ipcRenderer.invoke('interlocking:occupy-track', trackId),
  clearTrack: (trackId) => ipcRenderer.invoke('interlocking:clear-track', trackId)
}

contextBridge.exposeInMainWorld('interlockingAPI', interlockingAPI)
