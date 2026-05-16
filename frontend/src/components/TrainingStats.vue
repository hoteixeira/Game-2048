<template>
  <div v-if="totalTrainedEpisodes > 0" class="bg-white dark:bg-gray-800 rounded-xl shadow-sm p-5 space-y-3 w-full border border-gray-100 dark:border-gray-700 transition-colors duration-300">
    <h2 class="text-lg font-bold text-gray-700 dark:text-gray-200 flex items-center gap-2">
      <ChartBarIcon class="w-5 h-5" />
      Training Stats
    </h2>

    <div class="grid grid-cols-2 gap-3">
      <div class="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-3 text-center">
        <div class="text-xs text-gray-500 dark:text-gray-400 uppercase">Episodes</div>
        <div class="text-xl font-bold text-gray-800 dark:text-gray-100">{{ totalTrainedEpisodes }}</div>
      </div>
      <div class="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-3 text-center">
        <div class="text-xs text-gray-500 dark:text-gray-400 uppercase">Epsilon</div>
        <div class="text-xl font-bold text-gray-800 dark:text-gray-100">{{ epsilon.toFixed(3) }}</div>
      </div>
      <div class="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-3 text-center">
        <div class="text-xs text-gray-500 dark:text-gray-400 uppercase">Avg Score</div>
        <div class="text-xl font-bold text-blue-600 dark:text-blue-400">{{ recentAvgScore }}</div>
      </div>
      <div class="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-3 text-center">
        <div class="text-xs text-gray-500 dark:text-gray-400 uppercase">Max Tile</div>
        <div class="text-xl font-bold text-green-600 dark:text-green-400">{{ recentMaxTile }}</div>
      </div>
    </div>

    <!-- Score chart -->
    <div class="mt-3">
      <div class="text-xs text-gray-500 dark:text-gray-400 mb-1">Score History</div>
      <div class="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-2 h-32 flex items-end gap-px overflow-hidden">
        <div
          v-for="(m, i) in chartData"
          :key="i"
          class="bg-indigo-400 dark:bg-indigo-500 hover:bg-indigo-500 dark:hover:bg-indigo-400 rounded-t-sm transition-colors flex-1 min-w-[2px]"
          :style="{ height: `${m.height}%` }"
          :title="`Ep ${m.episode}: ${m.score}`"
        />
      </div>
    </div>

    <div class="text-xs text-gray-400 dark:text-gray-500">
      Loss: {{ recentAvgLoss.toFixed(6) }}
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue'
import { ChartBarIcon } from '@heroicons/vue/24/solid'
import { useAgent } from '../composables/useAgent'

const {
  totalTrainedEpisodes, epsilon, recentAvgScore,
  recentMaxTile, recentAvgLoss, metricsHistory,
} = useAgent()

const chartData = computed(() => {
  const data = metricsHistory.value.slice(-100)
  if (!data.length) return []
  const maxScore = Math.max(...data.map((d) => d.score), 1)
  return data.map((d) => ({
    height: Math.max((d.score / maxScore) * 100, 2),
    score: d.score,
    episode: d.episode,
  }))
})
</script>
