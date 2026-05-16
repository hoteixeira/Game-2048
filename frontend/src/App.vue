<template>
  <div class="min-h-screen bg-gray-100 dark:bg-gray-950 flex flex-col transition-colors duration-300">
    <!-- Theme toggle -->
    <div class="absolute top-4 right-4 z-50">
      <button
        @click="toggleTheme"
        class="flex items-center justify-center w-10 h-10 rounded-full bg-white dark:bg-gray-800 shadow-md hover:shadow-lg transition-all duration-300 border border-gray-200 dark:border-gray-700"
        :title="theme === 'light' ? 'Switch to dark mode' : 'Switch to light mode'"
      >
        <SunIcon v-if="theme === 'dark'" class="w-5 h-5 text-amber-400" />
        <MoonIcon v-else class="w-5 h-5 text-indigo-500" />
      </button>
    </div>

    <!-- Main content -->
    <div class="flex-1 flex justify-center py-10 px-4">
      <div class="flex gap-8 items-start max-w-5xl w-full">
        <!-- Game board -->
        <div class="flex-shrink-0">
          <GameBoard />
        </div>

        <!-- Right panel -->
        <div class="flex flex-col gap-4 w-80">
          <BackendSelector />
          <ControlPanel />
          <AiHints v-if="!gameOver" />
        </div>
      </div>
    </div>

    <!-- Debug box at bottom -->
    <div class="px-4 pb-4">
      <DebugBox />
    </div>
  </div>
</template>

<script setup>
import { onMounted, onUnmounted, watch } from 'vue'
import GameBoard from './components/GameBoard.vue'
import BackendSelector from './components/BackendSelector.vue'
import ControlPanel from './components/ControlPanel.vue'
import AiHints from './components/AiHints.vue'
import DebugBox from './components/DebugBox.vue'
import { useGame } from './composables/useGame'
import { useAgent } from './composables/useAgent'
import { useHints } from './composables/useHints'
import { useTheme } from './composables/useTheme'
import { SunIcon, MoonIcon } from '@heroicons/vue/24/solid'

const { newGame, handleKeydown, board, gameId, mode, gameOver } = useGame()
const { fetchStatus, connectWs, disconnectWs } = useAgent()
const { fetchHints, clearHints } = useHints()
const { theme, toggleTheme } = useTheme()

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown)
  await newGame()
  await fetchStatus()
  connectWs()
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
  disconnectWs()
})

watch([board, mode], () => {
  if (mode.value === 'human' && gameId.value && !gameOver.value) {
    fetchHints(gameId.value)
  } else {
    clearHints()
  }
}, { deep: true })
</script>
