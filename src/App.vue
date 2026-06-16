<template>
  <div class="app-container">
    <header class="app-header">
      <h1>铁路联锁仿真系统 - {{ stationName }}</h1>
      <div v-if="store.error" class="error-banner">
        <span>{{ store.error }}</span>
        <button @click="store.error = null">关闭</button>
      </div>
    </header>
    <div class="app-main">
      <div class="canvas-container">
        <StationCanvas />
      </div>
      <aside class="control-panel">
        <ControlPanel />
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useInterlockingStore } from '@/stores/interlocking'
import StationCanvas from '@/components/StationCanvas.vue'
import ControlPanel from '@/components/ControlPanel.vue'

const store = useInterlockingStore()

const stationName = computed(() => store.state?.station.name || '加载中...')

onMounted(async () => {
  await store.loadStation('示例站场')
})
</script>

<style scoped>
.app-container {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background-color: #1a1a2e;
}

.app-header {
  padding: 12px 24px;
  background: linear-gradient(135deg, #16213e 0%, #0f3460 100%);
  border-bottom: 2px solid #e94560;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
}

.app-header h1 {
  font-size: 20px;
  font-weight: 600;
  color: #ffffff;
  letter-spacing: 1px;
}

.error-banner {
  margin-top: 8px;
  padding: 8px 12px;
  background-color: rgba(233, 69, 96, 0.2);
  border: 1px solid #e94560;
  border-radius: 4px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 14px;
  color: #ff6b81;
}

.error-banner button {
  padding: 4px 12px;
  background-color: #e94560;
  border: none;
  border-radius: 3px;
  color: white;
  font-size: 12px;
}

.app-main {
  flex: 1;
  display: flex;
  overflow: hidden;
}

.canvas-container {
  flex: 1;
  overflow: auto;
  padding: 20px;
  background-color: #0d1b2a;
}

.control-panel {
  width: 360px;
  background-color: #16213e;
  border-left: 1px solid #2d3a4f;
  overflow-y: auto;
}
</style>
