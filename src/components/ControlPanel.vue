<template>
  <div class="control-panel">
    <section class="panel-section">
      <h3>进路排列</h3>
      <div class="route-selection">
        <div class="selection-row">
          <span class="label">始端信号机:</span>
          <span class="value" :class="{ highlighted: store.selectedStartSignal }">
            {{ startSignalName || '未选择' }}
          </span>
        </div>
        <div class="selection-row">
          <span class="label">终端信号机:</span>
          <span class="value" :class="{ highlighted: store.selectedEndSignal }">
            {{ endSignalName || '未选择' }}
          </span>
        </div>
        <div class="button-group">
          <button
            class="btn btn-primary"
            :disabled="!canSetRoute || store.loading"
            @click="handleSetRoute"
          >
            {{ store.loading ? '处理中...' : '排列进路' }}
          </button>
          <button
            class="btn btn-secondary"
            :disabled="!store.selectedStartSignal && !store.selectedEndSignal"
            @click="store.clearSelection"
          >
            清除选择
          </button>
        </div>
        <p class="hint">点击沙盘上的信号机选择始端和终端</p>
      </div>
    </section>

    <section class="panel-section">
      <h3>进路管理</h3>
      <div v-if="activeRoutes.length === 0" class="empty-state">
        暂无已排列的进路
      </div>
      <div v-else class="active-routes-list">
        <div v-for="route in activeRoutes" :key="route.id" class="route-item">
          <div class="route-info">
            <span class="route-name">{{ getRouteDisplayName(route) }}</span>
            <span class="route-status">已锁闭</span>
          </div>
          <button
            class="btn btn-danger btn-small"
            @click="handleCancelRoute(route.start_signal)"
          >
            取消进路
          </button>
        </div>
      </div>
    </section>

    <section class="panel-section">
      <h3>道岔控制</h3>
      <div class="switches-list">
        <div v-for="sw in switchesList" :key="sw.id" class="switch-item">
          <div class="switch-info">
            <span class="switch-name">{{ sw.name }}</span>
            <span class="switch-position" :class="sw.current_position">
              {{ sw.current_position === 'normal' ? '定位' : '反位' }}
            </span>
            <span class="switch-state" :class="sw.state">
              {{ getSwitchStateText(sw.state) }}
            </span>
          </div>
          <div class="switch-actions">
            <button
              class="btn btn-small"
              :disabled="sw.state !== 'unlocked' || sw.current_position === 'normal'"
              @click="store.throwSwitch(sw.id, 'normal')"
            >
              扳定位
            </button>
            <button
              class="btn btn-small"
              :disabled="sw.state !== 'unlocked' || sw.current_position === 'reverse'"
              @click="store.throwSwitch(sw.id, 'reverse')"
            >
              扳反位
            </button>
          </div>
        </div>
      </div>
    </section>

    <section class="panel-section">
      <h3>轨道仿真</h3>
      <p class="section-desc">模拟列车占用/出清轨道区段</p>
      <div class="tracks-list">
        <div v-for="track in tracksList" :key="track.id" class="track-item">
          <div class="track-info">
            <span class="track-name">{{ track.name }}</span>
            <span class="track-status" :class="{ occupied: track.occupied, locked: track.route_locked }">
              {{ getTrackStatusText(track) }}
            </span>
          </div>
          <div class="track-actions">
            <button
              class="btn btn-danger btn-small"
              :disabled="track.occupied"
              @click="store.occupyTrack(track.id)"
            >
              占用
            </button>
            <button
              class="btn btn-success btn-small"
              :disabled="!track.occupied"
              @click="store.clearTrack(track.id)"
            >
              出清
            </button>
          </div>
        </div>
      </div>
    </section>

    <section class="panel-section">
      <h3>信号机状态</h3>
      <div class="signals-list">
        <div v-for="signal in signalsList" :key="signal.id" class="signal-item">
          <span class="signal-name">{{ signal.name }}</span>
          <span class="signal-state" :class="signal.state">
            {{ getSignalStateText(signal.state) }}
          </span>
        </div>
      </div>
    </section>

    <section class="panel-section">
      <h3>系统操作</h3>
      <div class="button-group">
        <button class="btn btn-secondary" @click="store.applyBinaryState">
          刷新状态
        </button>
        <button
          class="btn btn-secondary"
          @click="store.loadStation('示例站场')"
        >
          重置站场
        </button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useInterlockingStore } from '@/stores/interlocking'
import type { Route, Switch, TrackSegment, Signal } from '@/types/interlocking'

const store = useInterlockingStore()

const startSignalName = computed(() => {
  if (!store.selectedStartSignal) return ''
  return store.state?.station.signals[store.selectedStartSignal]?.name || ''
})

const endSignalName = computed(() => {
  if (!store.selectedEndSignal) return ''
  return store.state?.station.signals[store.selectedEndSignal]?.name || ''
})

const canSetRoute = computed(() => {
  return store.selectedStartSignal !== null && store.selectedEndSignal !== null
})

const activeRoutes = computed((): Route[] => {
  const activeIds = Object.keys(store.state?.active_routes || {})
  return activeIds
    .map(id => store.state?.station.routes[id])
    .filter((r): r is Route => r !== undefined)
})

const switchesList = computed((): Switch[] => {
  return Object.values(store.state?.station.switches || {})
})

const tracksList = computed((): TrackSegment[] => {
  return Object.values(store.state?.station.tracks || {})
})

const signalsList = computed((): Signal[] => {
  return Object.values(store.state?.station.signals || {})
})

function getRouteDisplayName(route: Route): string {
  const startName = store.state?.station.signals[route.start_signal]?.name || route.start_signal
  const endName = store.state?.station.signals[route.end_signal]?.name || route.end_signal
  return `${startName} → ${endName}`
}

function getSwitchStateText(state: string): string {
  switch (state) {
    case 'unlocked': return '未锁'
    case 'locked_normal': return '锁定位'
    case 'locked_reverse': return '锁反位'
    default: return state
  }
}

function getTrackStatusText(track: TrackSegment): string {
  if (track.occupied) return '占用'
  if (track.route_locked) return '锁闭'
  return '空闲'
}

function getSignalStateText(state: string): string {
  switch (state) {
    case 'red': return '红灯'
    case 'green': return '绿灯'
    case 'yellow': return '黄灯'
    default: return state
  }
}

async function handleSetRoute() {
  if (store.selectedStartSignal && store.selectedEndSignal) {
    await store.setRoute(store.selectedStartSignal, store.selectedEndSignal)
  }
}

async function handleCancelRoute(startSignal: string) {
  await store.cancelRoute(startSignal)
}
</script>

<style scoped>
.control-panel {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.panel-section {
  background-color: #1a2744;
  border-radius: 8px;
  padding: 16px;
  border: 1px solid #2d3a4f;
}

.panel-section h3 {
  font-size: 14px;
  font-weight: 600;
  color: #e2e8f0;
  margin-bottom: 12px;
  padding-bottom: 8px;
  border-bottom: 1px solid #2d3a4f;
}

.section-desc {
  font-size: 12px;
  color: #718096;
  margin-bottom: 10px;
}

.route-selection {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.selection-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  background-color: #0f1b2e;
  border-radius: 4px;
}

.selection-row .label {
  font-size: 13px;
  color: #a0aec0;
}

.selection-row .value {
  font-size: 14px;
  font-weight: 600;
  color: #718096;
}

.selection-row .value.highlighted {
  color: #f6e05e;
}

.button-group {
  display: flex;
  gap: 8px;
  margin-top: 4px;
}

.btn {
  padding: 8px 16px;
  border: none;
  border-radius: 4px;
  font-size: 13px;
  font-weight: 500;
  transition: all 0.2s ease;
}

.btn:hover:not(:disabled) {
  transform: translateY(-1px);
}

.btn-small {
  padding: 4px 10px;
  font-size: 12px;
}

.btn-primary {
  background: linear-gradient(135deg, #38a169 0%, #2f855a 100%);
  color: white;
}

.btn-secondary {
  background-color: #4a5568;
  color: white;
}

.btn-danger {
  background: linear-gradient(135deg, #e53e3e 0%, #c53030 100%);
  color: white;
}

.btn-success {
  background: linear-gradient(135deg, #38a169 0%, #2f855a 100%);
  color: white;
}

.hint {
  font-size: 11px;
  color: #718096;
  margin-top: 4px;
  font-style: italic;
}

.empty-state {
  padding: 16px;
  text-align: center;
  color: #718096;
  font-size: 13px;
  background-color: #0f1b2e;
  border-radius: 4px;
}

.active-routes-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.route-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 12px;
  background-color: #0f1b2e;
  border-radius: 4px;
  border-left: 3px solid #38a169;
}

.route-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.route-name {
  font-size: 13px;
  font-weight: 600;
  color: #e2e8f0;
}

.route-status {
  font-size: 11px;
  color: #38a169;
}

.switches-list,
.tracks-list,
.signals-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.switch-item,
.track-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  background-color: #0f1b2e;
  border-radius: 4px;
}

.switch-info,
.track-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.switch-name,
.track-name,
.signal-name {
  font-size: 13px;
  font-weight: 600;
  color: #e2e8f0;
}

.switch-position,
.switch-state,
.track-status,
.signal-state {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 10px;
  font-weight: 500;
}

.switch-position.normal {
  background-color: #2c5282;
  color: #bee3f8;
}

.switch-position.reverse {
  background-color: #744210;
  color: #feebc8;
}

.switch-state.unlocked {
  background-color: #4a5568;
  color: #e2e8f0;
}

.switch-state.locked_normal,
.switch-state.locked_reverse {
  background-color: #276749;
  color: #c6f6d5;
}

.track-status {
  background-color: #2f855a;
  color: #c6f6d5;
}

.track-status.occupied {
  background-color: #c53030;
  color: #fed7d7;
}

.track-status.locked {
  background-color: #2b6cb0;
  color: #bee3f8;
}

.signal-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 6px 12px;
  background-color: #0f1b2e;
  border-radius: 4px;
}

.signal-state.red {
  background-color: #c53030;
  color: #fed7d7;
}

.signal-state.green {
  background-color: #2f855a;
  color: #c6f6d5;
}

.signal-state.yellow {
  background-color: #d69e2e;
  color: #fefcbf;
}

.switch-actions,
.track-actions {
  display: flex;
  gap: 6px;
}
</style>
