<template>
  <div class="station-canvas" ref="canvasContainer">
    <svg
      :width="svgSize[0] + 100"
      :height="svgSize[1] + 100"
      :viewBox="`-50 -50 ${svgSize[0] + 100} ${svgSize[1] + 100}`"
      class="svg-canvas"
    >
      <defs>
        <pattern id="grid" width="50" height="50" patternUnits="userSpaceOnUse">
          <path d="M 50 0 L 0 0 0 50" fill="none" stroke="#2a3a4f" stroke-width="0.5" />
        </pattern>
        <filter id="glow-green">
          <feGaussianBlur stdDeviation="3" result="coloredBlur" />
          <feMerge>
            <feMergeNode in="coloredBlur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
        <filter id="glow-red">
          <feGaussianBlur stdDeviation="3" result="coloredBlur" />
          <feMerge>
            <feMergeNode in="coloredBlur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
        <filter id="glow-yellow">
          <feGaussianBlur stdDeviation="3" result="coloredBlur" />
          <feMerge>
            <feMergeNode in="coloredBlur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
      </defs>

      <rect x="0" y="0" :width="svgSize[0]" :height="svgSize[1]" fill="url(#grid)" />

      <g class="tracks">
        <g v-for="track in tracksArray" :key="track.id">
          <line
            :x1="track.start[0]"
            :y1="track.start[1]"
            :x2="track.end[0]"
            :y2="track.end[1]"
            :stroke="getTrackStrokeColor(track)"
            stroke-width="14"
            stroke-linecap="round"
            class="track-base"
          />
          <line
            :x1="track.start[0]"
            :y1="track.start[1]"
            :x2="track.end[0]"
            :y2="track.end[1]"
            :stroke="getTrackInnerColor(track)"
            stroke-width="8"
            stroke-linecap="round"
            class="track-inner"
          />
          <line
            :x1="track.start[0]"
            :y1="track.start[1]"
            :x2="track.end[0]"
            :y2="track.end[1]"
            stroke="#1a1a2e"
            stroke-width="3"
            stroke-dasharray="8,6"
            stroke-linecap="round"
            class="track-center"
          />
          <text
            :x="(track.start[0] + track.end[0]) / 2"
            :y="(track.start[1] + track.end[1]) / 2 - 18"
            text-anchor="middle"
            fill="#a0aec0"
            font-size="12"
            font-weight="500"
          >
            {{ track.name }}
          </text>
          <text
            v-if="getTrackUnlockLabel(track)"
            :x="(track.start[0] + track.end[0]) / 2"
            :y="(track.start[1] + track.end[1]) / 2 + 22"
            text-anchor="middle"
            :fill="track.occupied ? '#fc8181' : track.unlock_stage === 'unlocked' ? '#d6bcfa' : track.unlock_stage === 'point3_cleared' || track.unlock_stage === 'unlocking' ? '#f6e05e' : '#9ae6b4'"
            font-size="14"
            font-weight="bold"
          >
            {{ getTrackUnlockLabel(track) }}
          </text>
        </g>
      </g>

      <g class="switches">
        <g v-for="sw in switchesArray" :key="sw.id" @click="handleSwitchClick(sw.id)">
          <circle
            :cx="sw.position[0]"
            :cy="sw.position[1]"
            r="18"
            :fill="getSwitchFillColor(sw)"
            stroke="#4a5568"
            stroke-width="2"
            class="switch-base"
          />
          <g :transform="getSwitchTransform(sw)">
            <rect
              x="-12"
              y="-3"
              width="24"
              height="6"
              rx="2"
              fill="#2d3748"
            />
          </g>
          <text
            :x="sw.position[0]"
            :y="sw.position[1] + 35"
            text-anchor="middle"
            fill="#e2e8f0"
            font-size="11"
            font-weight="600"
          >
            {{ sw.name }}
          </text>
          <text
            :x="sw.position[0]"
            :y="sw.position[1] + 3"
            text-anchor="middle"
            :fill="sw.state === 'unlocked' ? '#a0aec0' : '#f6e05e'"
            font-size="10"
            font-weight="bold"
          >
            {{ getSwitchStateLabel(sw) }}
          </text>
        </g>
      </g>

      <g class="signals">
        <g
          v-for="signal in signalsArray"
          :key="signal.id"
          @click="handleSignalClick(signal.id)"
          class="signal-group"
        >
          <g :transform="`translate(${signal.position[0]}, ${signal.position[1]}) rotate(${signal.rotation})`">
            <rect
              x="-6"
              y="-25"
              width="12"
              height="35"
              rx="3"
              fill="#2d3748"
              stroke="#4a5568"
              stroke-width="1"
            />
            <circle
              cx="0"
              cy="-18"
              r="5"
              :fill="signal.state === 'red' ? '#e53e3e' : '#4a1818'"
              :filter="signal.state === 'red' ? 'url(#glow-red)' : 'none'"
              class="signal-light signal-red"
            />
            <circle
              cx="0"
              cy="-6"
              r="5"
              :fill="signal.state === 'green' ? '#38a169' : '#1a3d2a'"
              :filter="signal.state === 'green' ? 'url(#glow-green)' : 'none'"
              class="signal-light signal-green"
            />
            <circle
              cx="0"
              cy="6"
              r="5"
              :fill="signal.state === 'yellow' ? '#ecc94b' : '#4a3d18'"
              :filter="signal.state === 'yellow' ? 'url(#glow-yellow)' : 'none'"
              class="signal-light signal-yellow"
            />
          </g>
          <text
            :x="signal.position[0]"
            :y="signal.position[1] + (signal.rotation === 180 ? -32 : 28)"
            text-anchor="middle"
            :fill="isSignalSelected(signal.id) ? '#f6e05e' : '#a0aec0'"
            font-size="12"
            font-weight="600"
          >
            {{ signal.name }}
          </text>
          <circle
            v-if="isSignalSelected(signal.id)"
            :cx="signal.position[0]"
            :cy="signal.position[1]"
            r="28"
            fill="none"
            stroke="#f6e05e"
            stroke-width="2"
            stroke-dasharray="4,4"
            class="signal-selected-ring"
          />
        </g>
      </g>

      <g class="routes-highlight">
        <g v-for="route in activeRoutesArray" :key="route.id">
          <g v-for="(track, idx) in route.tracks" :key="`${route.id}-${idx}`">
            <line
              v-if="getTrack(track.track_id)"
              :x1="getTrack(track.track_id)!.start[0]"
              :y1="getTrack(track.track_id)!.start[1]"
              :x2="getTrack(track.track_id)!.end[0]"
              :y2="getTrack(track.track_id)!.end[1]"
              stroke="#38a169"
              stroke-width="4"
              stroke-linecap="round"
              opacity="0.7"
              class="route-highlight"
            />
          </g>
        </g>
      </g>
    </svg>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useInterlockingStore } from '@/stores/interlocking'
import type { TrackSegment, Switch, Route } from '@/types/interlocking'

const store = useInterlockingStore()

const svgSize = computed(() => store.state?.station.size || [900, 500])

const tracksArray = computed(() => {
  const t = store.state?.station.tracks
  return t ? Object.values(t) : []
})

const switchesArray = computed(() => {
  const s = store.state?.station.switches
  return s ? Object.values(s) : []
})

const signalsArray = computed(() => {
  const s = store.state?.station.signals
  return s ? Object.values(s) : []
})

const activeRoutesArray = computed((): Route[] => {
  const activeIds = Object.keys(store.state?.active_routes || {})
  return activeIds
    .map(id => store.state?.station.routes[id])
    .filter((r): r is Route => r !== undefined)
})

function getTrackStrokeColor(track: TrackSegment): string {
  if (track.occupied) return '#e53e3e'
  if (track.unlock_stage === 'point3_cleared' || track.unlock_stage === 'unlocking') return '#d69e2e'
  if (track.unlock_stage === 'unlocked') return '#805ad5'
  if (track.route_locked) return '#38a169'
  return '#4a5568'
}

function getTrackInnerColor(track: TrackSegment): string {
  if (track.occupied) return '#c53030'
  if (track.unlock_stage === 'point3_cleared' || track.unlock_stage === 'unlocking') return '#b7791f'
  if (track.unlock_stage === 'unlocked') return '#6b46c1'
  if (track.route_locked) return '#2f855a'
  return '#2d3748'
}

function getTrackUnlockLabel(track: TrackSegment): string {
  switch (track.unlock_stage) {
    case 'idle': return ''
    case 'point1_approach': return '①'
    case 'point2_occupied': return '②'
    case 'point3_cleared': return '③'
    case 'unlocking': return '解'
    case 'unlocked': return '✓'
    default: return ''
  }
}

function getSwitchFillColor(sw: Switch): string {
  if (sw.state !== 'unlocked' && sw.locked_by_route) return '#276749'
  if (sw.state !== 'unlocked') return '#2b6cb0'
  if (sw.current_position === 'normal') return '#2d3748'
  return '#744210'
}

function getSwitchTransform(sw: Switch): string {
  const baseRotation = sw.current_position === 'normal' ? 0 : 45
  return `translate(${sw.position[0]}, ${sw.position[1]}) rotate(${baseRotation + (sw.normal_rotation || 0)})`
}

function getSwitchStateLabel(sw: Switch): string {
  switch (sw.state) {
    case 'locked_normal': return '定'
    case 'locked_reverse': return '反'
    default: return sw.current_position === 'normal' ? '定' : '反'
  }
}

function isSignalSelected(signalId: string): boolean {
  return store.selectedStartSignal === signalId || store.selectedEndSignal === signalId
}

function getTrack(trackId: string): TrackSegment | undefined {
  return store.state?.station.tracks[trackId]
}

function handleSignalClick(signalId: string) {
  const signal = store.state?.station.signals[signalId]
  if (!signal) return

  if (store.selectedStartSignal === null) {
    store.selectStartSignal(signalId)
  } else if (store.selectedEndSignal === null && store.selectedStartSignal !== signalId) {
    store.selectEndSignal(signalId)
  } else {
    store.clearSelection()
    store.selectStartSignal(signalId)
  }
}

function handleSwitchClick(switchId: string) {
  const sw = store.state?.station.switches[switchId]
  if (!sw || sw.state !== 'unlocked') return

  const nextPosition = sw.current_position === 'normal' ? 'reverse' : 'normal'
  store.throwSwitch(switchId, nextPosition)
}
</script>

<style scoped>
.station-canvas {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #0d1b2a;
  border-radius: 8px;
  overflow: auto;
}

.svg-canvas {
  background-color: #0d1b2a;
  border-radius: 4px;
}

.track-base,
.track-inner,
.track-center {
  transition: stroke 0.3s ease;
}

.switch-base {
  cursor: pointer;
  transition: all 0.3s ease;
}

.switch-base:hover {
  filter: brightness(1.2);
}

.signal-group {
  cursor: pointer;
}

.signal-group:hover .signal-light {
  filter: brightness(1.3);
}

.signal-light {
  transition: all 0.3s ease;
}

.signal-selected-ring {
  animation: rotate 8s linear infinite;
}

@keyframes rotate {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

.route-highlight {
  animation: pulse 2s ease-in-out infinite;
}

@keyframes pulse {
  0%, 100% { opacity: 0.4; }
  50% { opacity: 0.8; }
}
</style>
