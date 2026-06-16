import { defineStore } from 'pinia'
import type { InterlockingState } from '@/types/interlocking'
import { parseBinaryState, parseIdMap, type IdMap, type BinaryState } from '@/utils/binary-decoder'

interface InterlockingStoreState {
  state: InterlockingState | null
  loading: boolean
  error: string | null
  selectedStartSignal: string | null
  selectedEndSignal: string | null
  sharedBuffer: SharedArrayBuffer | null
  idMap: IdMap | null
  lastBinaryVersion: number
  rafId: number | null
}

export const useInterlockingStore = defineStore('interlocking', {
  state: (): InterlockingStoreState => ({
    state: null,
    loading: false,
    error: null,
    selectedStartSignal: null,
    selectedEndSignal: null,
    sharedBuffer: null,
    idMap: null,
    lastBinaryVersion: 0,
    rafId: null
  }),

  actions: {
    async loadStation(stationName: string) {
      this.loading = true
      this.error = null
      try {
        const result = await window.interlockingAPI.loadStation(stationName)
        if (result.success && result.data) {
          this.state = result.data
        } else {
          this.error = result.error || '加载站场失败'
        }
      } catch (e: any) {
        this.error = e.message || '加载站场时发生错误'
        this.initFallbackState()
      } finally {
        this.loading = false
      }

      this.setupSharedBuffer()
    },

    async setupSharedBuffer() {
      try {
        if (this.sharedBuffer) {
          this.startBinaryPolling()
          return
        }

        const removeBufferListener = window.interlockingAPI.onSharedBuffer((buffer) => {
          this.sharedBuffer = buffer
          this.applyBinaryState()
          this.startBinaryPolling()
          removeBufferListener()
        })

        const removeIdMapListener = window.interlockingAPI.onIdMap((ab) => {
          this.idMap = parseIdMap(ab)
          removeIdMapListener()
        })

        const buffer = await window.interlockingAPI.getSharedBuffer()
        if (buffer) {
          this.sharedBuffer = buffer
          this.applyBinaryState()
          this.startBinaryPolling()
        }

        const idMapAb = await window.interlockingAPI.getIdMap()
        if (idMapAb) {
          this.idMap = parseIdMap(idMapAb)
        }
      } catch (e: any) {
        this.error = e.message || '初始化共享缓冲区失败'
      }
    },

    startBinaryPolling() {
      if (this.rafId !== null) return

      const poll = () => {
        this.applyBinaryState()
        this.rafId = requestAnimationFrame(poll)
      }
      this.rafId = requestAnimationFrame(poll)
    },

    stopBinaryPolling() {
      if (this.rafId !== null) {
        cancelAnimationFrame(this.rafId)
        this.rafId = null
      }
    },

    applyBinaryState() {
      if (!this.sharedBuffer || !this.state) return

      try {
        const binary = parseBinaryState(this.sharedBuffer)
        if (!binary) return

        if (binary.version === this.lastBinaryVersion) return
        this.lastBinaryVersion = binary.version

        this.mergeBinaryState(binary)
      } catch {
      }
    },

    mergeBinaryState(binary: BinaryState) {
      if (!this.state) return

      const { station } = this.state

      for (const bt of binary.tracks) {
        const trackId = this.idMap?.trackByHash.get(bt.idHash)
        if (trackId && station.tracks[trackId]) {
          station.tracks[trackId].occupied = bt.occupied
          station.tracks[trackId].route_locked = bt.routeLocked
          station.tracks[trackId].previous_occupied = bt.previousOccupied
          const stageMap: Record<number, 'idle' | 'point1_approach' | 'point2_occupied' | 'point3_cleared' | 'unlocking' | 'unlocked'> = {
            0: 'idle',
            1: 'point1_approach',
            2: 'point2_occupied',
            3: 'point3_cleared',
            4: 'unlocking',
            5: 'unlocked'
          }
          station.tracks[trackId].unlock_stage = stageMap[bt.unlockStage] || 'idle'
        }
      }

      for (const bs of binary.switches) {
        const switchId = this.idMap?.switchByHash.get(bs.idHash)
        if (switchId && station.switches[switchId]) {
          station.switches[switchId].current_position = bs.position === 0 ? 'normal' : 'reverse'
          const stateMap: Record<number, 'unlocked' | 'locked_normal' | 'locked_reverse'> = {
            0: 'unlocked',
            1: 'locked_normal',
            2: 'locked_reverse'
          }
          station.switches[switchId].state = stateMap[bs.state] || 'unlocked'
          const routeEntry = this.idMap?.routeByHash.get(bs.lockedByRouteHash)
          station.switches[switchId].locked_by_route = routeEntry ? routeEntry.id : null
        }
      }

      for (const bsig of binary.signals) {
        const signalId = this.idMap?.signalByHash.get(bsig.idHash)
        if (signalId && station.signals[signalId]) {
          const stateMap: Record<number, 'red' | 'green' | 'yellow'> = {
            0: 'red',
            1: 'green',
            2: 'yellow'
          }
          station.signals[signalId].state = stateMap[bsig.state] || 'red'
        }
      }

      const newActiveRoutes: Record<string, string> = {}
      for (const br of binary.activeRoutes) {
        const routeEntry = this.idMap?.routeByHash.get(br.routeIdHash)
        if (routeEntry) {
          newActiveRoutes[routeEntry.id] = routeEntry.startSignal
          if (station.routes[routeEntry.id]) {
            station.routes[routeEntry.id].locked = true
          }
        }
      }

      for (const routeId of Object.keys(this.state.active_routes)) {
        if (!newActiveRoutes[routeId] && station.routes[routeId]) {
          station.routes[routeId].locked = false
        }
      }
      this.state.active_routes = newActiveRoutes
    },

    async setRoute(startSignal: string, endSignal: string) {
      this.loading = true
      this.error = null
      try {
        const result = await window.interlockingAPI.setRoute(startSignal, endSignal)
        if (result.success) {
          this.selectedStartSignal = null
          this.selectedEndSignal = null
        } else {
          this.error = result.error || '排列进路失败'
        }
      } catch (e: any) {
        this.error = e.message || '排列进路时发生错误'
      } finally {
        this.loading = false
      }
    },

    async cancelRoute(startSignal: string) {
      this.loading = true
      this.error = null
      try {
        const result = await window.interlockingAPI.cancelRoute(startSignal)
        if (!result.success) {
          this.error = result.error || '取消进路失败'
        }
      } catch (e: any) {
        this.error = e.message || '取消进路时发生错误'
      } finally {
        this.loading = false
      }
    },

    async throwSwitch(switchId: string, position: string) {
      this.loading = true
      this.error = null
      try {
        const result = await window.interlockingAPI.throwSwitch(switchId, position)
        if (!result.success) {
          this.error = result.error || '转换道岔失败'
        }
      } catch (e: any) {
        this.error = e.message || '转换道岔时发生错误'
      } finally {
        this.loading = false
      }
    },

    async occupyTrack(trackId: string) {
      this.loading = true
      this.error = null
      try {
        const result = await window.interlockingAPI.occupyTrack(trackId)
        if (!result.success) {
          this.error = result.error || '占用轨道失败'
        }
      } catch (e: any) {
        this.error = e.message || '占用轨道时发生错误'
      } finally {
        this.loading = false
      }
    },

    async clearTrack(trackId: string) {
      this.loading = true
      this.error = null
      try {
        const result = await window.interlockingAPI.clearTrack(trackId)
        if (!result.success) {
          this.error = result.error || '出清轨道失败'
        }
      } catch (e: any) {
        this.error = e.message || '出清轨道时发生错误'
      } finally {
        this.loading = false
      }
    },

    selectStartSignal(signalId: string) {
      this.selectedStartSignal = signalId
      if (this.selectedEndSignal && this.selectedStartSignal === this.selectedEndSignal) {
        this.selectedEndSignal = null
      }
    },

    selectEndSignal(signalId: string) {
      this.selectedEndSignal = signalId
      if (this.selectedStartSignal && this.selectedStartSignal === this.selectedEndSignal) {
        this.selectedStartSignal = null
      }
    },

    clearSelection() {
      this.selectedStartSignal = null
      this.selectedEndSignal = null
    },

    initFallbackState() {
      this.state = {
        station: {
          name: '示例站场',
          size: [900, 500],
          tracks: {
            'T-1': { id: 'T-1', name: '1G', start: [100, 200], end: [400, 200], occupied: false, route_locked: false, previous_occupied: false, unlock_stage: 'idle', locked_by_route: null },
            'T-2': { id: 'T-2', name: '2G', start: [100, 280], end: [400, 280], occupied: false, route_locked: false, previous_occupied: false, unlock_stage: 'idle', locked_by_route: null },
            'T-3': { id: 'T-3', name: '3G', start: [100, 360], end: [400, 360], occupied: false, route_locked: false, previous_occupied: false, unlock_stage: 'idle', locked_by_route: null },
            'T-4': { id: 'T-4', name: '4G', start: [500, 200], end: [800, 200], occupied: false, route_locked: false, previous_occupied: false, unlock_stage: 'idle', locked_by_route: null },
            'T-5': { id: 'T-5', name: '5G', start: [500, 280], end: [800, 280], occupied: false, route_locked: false, previous_occupied: false, unlock_stage: 'idle', locked_by_route: null },
            'T-6': { id: 'T-6', name: '6G', start: [500, 360], end: [800, 360], occupied: false, route_locked: false, previous_occupied: false, unlock_stage: 'idle', locked_by_route: null }
          },
          switches: {
            'W-1': {
              id: 'W-1', name: '1/3#', position: [450, 240],
              normal_rotation: 0, reverse_rotation: 0,
              current_position: 'normal', state: 'unlocked',
              tracks_normal: ['T-1', 'T-4'], tracks_reverse: ['T-2', 'T-5'],
              locked_by_route: null
            },
            'W-2': {
              id: 'W-2', name: '2/4#', position: [450, 320],
              normal_rotation: 0, reverse_rotation: 0,
              current_position: 'normal', state: 'unlocked',
              tracks_normal: ['T-2', 'T-5'], tracks_reverse: ['T-3', 'T-6'],
              locked_by_route: null
            }
          },
          signals: {
            'S-X1': { id: 'S-X1', name: 'X1', position: [80, 200], rotation: 0, state: 'red', protected_track: 'T-1' },
            'S-X2': { id: 'S-X2', name: 'X2', position: [80, 280], rotation: 0, state: 'red', protected_track: 'T-2' },
            'S-X3': { id: 'S-X3', name: 'X3', position: [80, 360], rotation: 0, state: 'red', protected_track: 'T-3' },
            'S-S1': { id: 'S-S1', name: 'S1', position: [820, 200], rotation: 180, state: 'red', protected_track: 'T-4' },
            'S-S2': { id: 'S-S2', name: 'S2', position: [820, 280], rotation: 180, state: 'red', protected_track: 'T-5' },
            'S-S3': { id: 'S-S3', name: 'S3', position: [820, 360], rotation: 180, state: 'red', protected_track: 'T-6' }
          },
          routes: {
            'R-X1-S1': {
              id: 'R-X1-S1', start_signal: 'S-X1', end_signal: 'S-S1',
              tracks: [{ track_id: 'T-1', required_state: false }, { track_id: 'T-4', required_state: false }],
              switches: [{ switch_id: 'W-1', required_position: 'normal' }],
              conflict_routes: ['R-X1-S2', 'R-X2-S1', 'R-X2-S2'], locked: false
            },
            'R-X1-S2': {
              id: 'R-X1-S2', start_signal: 'S-X1', end_signal: 'S-S2',
              tracks: [{ track_id: 'T-1', required_state: false }, { track_id: 'T-5', required_state: false }],
              switches: [{ switch_id: 'W-1', required_position: 'reverse' }],
              conflict_routes: ['R-X1-S1', 'R-X2-S1', 'R-X2-S2', 'R-X2-S3'], locked: false
            },
            'R-X2-S1': {
              id: 'R-X2-S1', start_signal: 'S-X2', end_signal: 'S-S1',
              tracks: [{ track_id: 'T-2', required_state: false }, { track_id: 'T-4', required_state: false }],
              switches: [{ switch_id: 'W-1', required_position: 'reverse' }],
              conflict_routes: ['R-X1-S1', 'R-X1-S2', 'R-X2-S2'], locked: false
            },
            'R-X2-S2': {
              id: 'R-X2-S2', start_signal: 'S-X2', end_signal: 'S-S2',
              tracks: [{ track_id: 'T-2', required_state: false }, { track_id: 'T-5', required_state: false }],
              switches: [
                { switch_id: 'W-1', required_position: 'normal' },
                { switch_id: 'W-2', required_position: 'normal' }
              ],
              conflict_routes: ['R-X1-S1', 'R-X1-S2', 'R-X2-S1', 'R-X2-S3', 'R-X3-S2', 'R-X3-S3'], locked: false
            },
            'R-X2-S3': {
              id: 'R-X2-S3', start_signal: 'S-X2', end_signal: 'S-S3',
              tracks: [{ track_id: 'T-2', required_state: false }, { track_id: 'T-6', required_state: false }],
              switches: [{ switch_id: 'W-2', required_position: 'reverse' }],
              conflict_routes: ['R-X1-S2', 'R-X2-S2', 'R-X3-S2', 'R-X3-S3'], locked: false
            },
            'R-X3-S2': {
              id: 'R-X3-S2', start_signal: 'S-X3', end_signal: 'S-S2',
              tracks: [{ track_id: 'T-3', required_state: false }, { track_id: 'T-5', required_state: false }],
              switches: [{ switch_id: 'W-2', required_position: 'reverse' }],
              conflict_routes: ['R-X2-S2', 'R-X2-S3', 'R-X3-S3'], locked: false
            },
            'R-X3-S3': {
              id: 'R-X3-S3', start_signal: 'S-X3', end_signal: 'S-S3',
              tracks: [{ track_id: 'T-3', required_state: false }, { track_id: 'T-6', required_state: false }],
              switches: [{ switch_id: 'W-2', required_position: 'normal' }],
              conflict_routes: ['R-X2-S2', 'R-X2-S3', 'R-X3-S2'], locked: false
            }
          }
        },
        active_routes: {}
      }
    }
  }
})
