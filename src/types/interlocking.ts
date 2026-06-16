export type SignalState = 'red' | 'green' | 'yellow'
export type SwitchPosition = 'normal' | 'reverse'
export type SwitchLockState = 'unlocked' | 'locked_normal' | 'locked_reverse'
export type TrackUnlockStage = 'idle' | 'point1_approach' | 'point2_occupied' | 'point3_cleared' | 'unlocking' | 'unlocked'

export interface TrackSegment {
  id: string
  name: string
  start: [number, number]
  end: [number, number]
  occupied: boolean
  route_locked: boolean
  previous_occupied: boolean
  unlock_stage: TrackUnlockStage
  locked_by_route: string | null
}

export interface Switch {
  id: string
  name: string
  position: [number, number]
  normal_rotation: number
  reverse_rotation: number
  current_position: SwitchPosition
  state: SwitchLockState
  tracks_normal: [string, string]
  tracks_reverse: [string, string]
  locked_by_route: string | null
}

export interface Signal {
  id: string
  name: string
  position: [number, number]
  rotation: number
  state: SignalState
  protected_track: string
}

export interface RouteElement {
  track_id: string
  required_state: boolean
}

export interface RouteSwitch {
  switch_id: string
  required_position: SwitchPosition
}

export interface Route {
  id: string
  start_signal: string
  end_signal: string
  tracks: RouteElement[]
  switches: RouteSwitch[]
  conflict_routes: string[]
  locked: boolean
}

export interface StationTopology {
  name: string
  size: [number, number]
  tracks: Record<string, TrackSegment>
  switches: Record<string, Switch>
  signals: Record<string, Signal>
  routes: Record<string, Route>
}

export interface InterlockingState {
  station: StationTopology
  active_routes: Record<string, string>
}
