const FNV_OFFSET_BASIS = 2166136261
const FNV_PRIME = 16777619

export function fnv1a(str: string): number {
  let hash = FNV_OFFSET_BASIS
  for (let i = 0; i < str.length; i++) {
    hash ^= str.charCodeAt(i)
    hash = Math.imul(hash, FNV_PRIME)
  }
  return hash >>> 0
}

function readUint32LE(buf: Uint8Array, offset: number): number {
  return (
    buf[offset] |
    (buf[offset + 1] << 8) |
    (buf[offset + 2] << 16) |
    ((buf[offset + 3] << 24) >>> 0)
  )
}

const HEADER_SIZE = 32
const TRACK_RECORD_SIZE = 20
const SWITCH_RECORD_SIZE = 16
const SIGNAL_RECORD_SIZE = 12
const ROUTE_RECORD_SIZE = 8

export interface BinaryTrackState {
  idHash: number
  occupied: boolean
  routeLocked: boolean
  previousOccupied: boolean
  unlockStage: number
}

export interface BinarySwitchState {
  idHash: number
  position: number
  state: number
  lockedByRouteHash: number
}

export interface BinarySignalState {
  idHash: number
  state: number
}

export interface BinaryRouteState {
  routeIdHash: number
  startSignalHash: number
}

export interface BinaryState {
  version: number
  tracks: BinaryTrackState[]
  switches: BinarySwitchState[]
  signals: BinarySignalState[]
  activeRoutes: BinaryRouteState[]
}

export function parseBinaryState(sab: SharedArrayBuffer): BinaryState | null {
  const buf = new Uint8Array(sab)
  if (buf.length < HEADER_SIZE) return null

  const magic = readUint32LE(buf, 0)
  if (magic !== 0x52494353) return null

  const version = readUint32LE(buf, 4)
  const trackCount = readUint32LE(buf, 8)
  const switchCount = readUint32LE(buf, 12)
  const signalCount = readUint32LE(buf, 16)
  const routeCount = readUint32LE(buf, 20)

  const tracks: BinaryTrackState[] = []
  let offset = HEADER_SIZE
  for (let i = 0; i < trackCount; i++) {
    const idHash = readUint32LE(buf, offset)
    const flags = readUint32LE(buf, offset + 4)
    const previousOccupied = readUint32LE(buf, offset + 12) !== 0
    const unlockStage = readUint32LE(buf, offset + 16)
    tracks.push({
      idHash,
      occupied: (flags & 1) !== 0,
      routeLocked: (flags & 2) !== 0,
      previousOccupied,
      unlockStage
    })
    offset += TRACK_RECORD_SIZE
  }

  const switches: BinarySwitchState[] = []
  for (let i = 0; i < switchCount; i++) {
    const idHash = readUint32LE(buf, offset)
    const position = readUint32LE(buf, offset + 4)
    const state = readUint32LE(buf, offset + 8)
    const lockedByRouteHash = readUint32LE(buf, offset + 12)
    switches.push({ idHash, position, state, lockedByRouteHash })
    offset += SWITCH_RECORD_SIZE
  }

  const signals: BinarySignalState[] = []
  for (let i = 0; i < signalCount; i++) {
    const idHash = readUint32LE(buf, offset)
    const state = readUint32LE(buf, offset + 4)
    signals.push({ idHash, state })
    offset += SIGNAL_RECORD_SIZE
  }

  const activeRoutes: BinaryRouteState[] = []
  for (let i = 0; i < routeCount; i++) {
    const routeIdHash = readUint32LE(buf, offset)
    const startSignalHash = readUint32LE(buf, offset + 4)
    activeRoutes.push({ routeIdHash, startSignalHash })
    offset += ROUTE_RECORD_SIZE
  }

  return { version, tracks, switches, signals, activeRoutes }
}

export interface IdMapEntry {
  id: string
  hash: number
}

export interface RouteIdMapEntry {
  id: string
  hash: number
  startSignal: string
  startSignalHash: number
  endSignal: string
  endSignalHash: number
  locked: boolean
}

export interface IdMap {
  tracks: IdMapEntry[]
  switches: IdMapEntry[]
  signals: IdMapEntry[]
  routes: RouteIdMapEntry[]
  trackByHash: Map<number, string>
  switchByHash: Map<number, string>
  signalByHash: Map<number, string>
  routeByHash: Map<number, RouteIdMapEntry>
}

function readString(buf: Uint8Array, offset: number): { str: string; nextOffset: number } {
  const len = readUint32LE(buf, offset)
  offset += 4
  const strBytes = buf.slice(offset, offset + len)
  const str = new TextDecoder().decode(strBytes)
  return { str, nextOffset: offset + len }
}

export function parseIdMap(ab: ArrayBuffer): IdMap | null {
  const buf = new Uint8Array(ab)
  if (buf.length < 16) return null

  const trackCount = readUint32LE(buf, 0)
  const switchCount = readUint32LE(buf, 4)
  const signalCount = readUint32LE(buf, 8)
  const routeCount = readUint32LE(buf, 12)

  let offset = 16

  const tracks: IdMapEntry[] = []
  for (let i = 0; i < trackCount; i++) {
    const { str, nextOffset } = readString(buf, offset)
    offset = nextOffset
    tracks.push({ id: str, hash: fnv1a(str) })
  }

  const switches: IdMapEntry[] = []
  for (let i = 0; i < switchCount; i++) {
    const { str, nextOffset } = readString(buf, offset)
    offset = nextOffset
    switches.push({ id: str, hash: fnv1a(str) })
  }

  const signals: IdMapEntry[] = []
  for (let i = 0; i < signalCount; i++) {
    const { str, nextOffset } = readString(buf, offset)
    offset = nextOffset
    signals.push({ id: str, hash: fnv1a(str) })
  }

  const routes: RouteIdMapEntry[] = []
  for (let i = 0; i < routeCount; i++) {
    const { str: id, nextOffset: o1 } = readString(buf, offset)
    offset = o1
    const { str: startSignal, nextOffset: o2 } = readString(buf, offset)
    offset = o2
    const { str: endSignal, nextOffset: o3 } = readString(buf, offset)
    offset = o3
    const locked = readUint32LE(buf, offset) !== 0
    offset += 4
    routes.push({
      id,
      hash: fnv1a(id),
      startSignal,
      startSignalHash: fnv1a(startSignal),
      endSignal,
      endSignalHash: fnv1a(endSignal),
      locked
    })
  }

  const trackByHash = new Map<number, string>()
  for (const t of tracks) trackByHash.set(t.hash, t.id)

  const switchByHash = new Map<number, string>()
  for (const s of switches) switchByHash.set(s.hash, s.id)

  const signalByHash = new Map<number, string>()
  for (const s of signals) signalByHash.set(s.hash, s.id)

  const routeByHash = new Map<number, RouteIdMapEntry>()
  for (const r of routes) routeByHash.set(r.hash, r)

  return { tracks, switches, signals, routes, trackByHash, switchByHash, signalByHash, routeByHash }
}
