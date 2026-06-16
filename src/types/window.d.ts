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

declare global {
  interface Window {
    interlockingAPI: InterlockingAPI
  }
}

export {}
