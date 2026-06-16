export interface InterlockingAPI {
  loadStation: (stationName: string) => Promise<{ success: boolean; data?: any; error?: string }>
  getState: () => Promise<{ success: boolean; data?: any; error?: string }>
  setRoute: (startSignal: string, endSignal: string) => Promise<{ success: boolean; data?: any; error?: string }>
  cancelRoute: (startSignal: string) => Promise<{ success: boolean; data?: any; error?: string }>
  throwSwitch: (switchId: string, position: string) => Promise<{ success: boolean; data?: any; error?: string }>
  occupyTrack: (trackId: string) => Promise<{ success: boolean; data?: any; error?: string }>
  clearTrack: (trackId: string) => Promise<{ success: boolean; data?: any; error?: string }>
}

declare global {
  interface Window {
    interlockingAPI: InterlockingAPI
  }
}

export {}
