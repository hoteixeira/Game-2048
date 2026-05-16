<template>
  <div class="bg-white dark:bg-gray-800 rounded-xl shadow-sm p-4 w-full border border-gray-100 dark:border-gray-700 transition-colors duration-300">
    <div class="flex items-center justify-between mb-3">
      <h2 class="text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wider flex items-center gap-2">
        <ServerIcon class="w-4 h-4" />
        Backend
      </h2>
    </div>

    <div class="flex gap-2">
      <button
        v-for="backend in BACKENDS"
        :key="backend.id"
        @click="handleSelect(backend.id)"
        :class="[
          'flex-1 flex flex-col items-center py-2.5 px-3 rounded-lg border-2 transition text-left',
          selectedBackend === backend.id
            ? backend.id === 'rust'
              ? 'border-orange-400 bg-orange-50 dark:bg-orange-900/20 text-orange-800 dark:text-orange-300'
              : 'border-blue-400 bg-blue-50 dark:bg-blue-900/20 text-blue-800 dark:text-blue-300'
            : 'border-gray-200 dark:border-gray-600 bg-gray-50 dark:bg-gray-700/50 text-gray-500 dark:text-gray-400 hover:border-gray-300 dark:hover:border-gray-500',
        ]"
      >
        <span class="text-xs font-bold">{{ backend.label }}</span>
        <span class="text-[10px] mt-0.5 leading-tight opacity-80">{{ backend.description }}</span>
      </button>
    </div>

    <div class="mt-3 flex items-center gap-1.5 text-xs">
      <span
        :class="[
          'w-2 h-2 rounded-full',
          healthy ? 'bg-green-400' : 'bg-red-400'
        ]"
      />
      <span :class="healthy ? 'text-green-600 dark:text-green-400' : 'text-red-600 dark:text-red-400'">
        {{ healthy ? `${activeBackend.label} connected` : 'Backend unavailable' }}
      </span>
    </div>
  </div>
</template>

<script setup>
import { ref, watch, onMounted } from 'vue'
import { ServerIcon } from '@heroicons/vue/24/solid'
import { useBackend, BACKENDS } from '../composables/useBackend'
import { useGame } from '../composables/useGame'
import { useAgent } from '../composables/useAgent'
import { useModels } from '../composables/useModels'

const { selectedBackend, activeBackend, selectBackend, apiUrl } = useBackend()
const { newGame } = useGame()
const { fetchStatus, disconnectWs, connectWs } = useAgent()
const { fetchModels } = useModels()

const healthy = ref(true)

async function checkHealth() {
  try {
    const res = await fetch(apiUrl('/api/health'), { signal: AbortSignal.timeout(3000) })
    healthy.value = res.ok
  } catch {
    healthy.value = false
  }
}

async function handleSelect(id) {
  if (id === selectedBackend.value) return
  selectBackend(id)
  disconnectWs()
  await checkHealth()
  await newGame()
  await fetchModels()
  await fetchStatus()
  connectWs()
}

onMounted(checkHealth)
watch(selectedBackend, checkHealth)
</script>
