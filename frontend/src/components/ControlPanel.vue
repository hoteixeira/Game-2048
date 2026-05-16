<template>
  <div class="bg-white dark:bg-gray-800 rounded-xl shadow-sm p-5 space-y-4 w-full border border-gray-100 dark:border-gray-700 transition-colors duration-300">
    <h2 class="text-lg font-bold text-gray-700 dark:text-gray-200 flex items-center gap-2">
      <Cog6ToothIcon class="w-5 h-5" />
      Controls
    </h2>

    <div class="space-y-2">
      <button
        @click="newGame"
        class="w-full flex items-center justify-center gap-2 bg-orange-500 hover:bg-orange-600 text-white font-semibold py-2.5 px-4 rounded-lg transition shadow-sm"
      >
        <ArrowPathIcon class="w-5 h-5" />
        New Game
      </button>

      <button
        @click="toggleMode"
        :class="mode === 'human' ? 'bg-blue-500 hover:bg-blue-600' : 'bg-purple-500 hover:bg-purple-600'"
        class="w-full flex items-center justify-center gap-2 text-white font-semibold py-2 px-3 rounded-lg transition text-sm shadow-sm"
      >
        <UserIcon v-if="mode === 'human'" class="w-4 h-4" />
        <CpuChipIcon v-else class="w-4 h-4" />
        {{ mode === 'human' ? 'Human Mode' : 'AI Mode' }}
      </button>

      <div v-if="mode === 'ai'" class="flex gap-2">
        <button
          @click="handleAiStep"
          :disabled="gameOver"
          class="flex-1 flex items-center justify-center gap-2 bg-green-500 hover:bg-green-600 disabled:bg-gray-300 dark:disabled:bg-gray-600 text-white font-semibold py-2 px-3 rounded-lg transition text-sm shadow-sm"
        >
          <ChevronRightIcon class="w-4 h-4" />
          Step
        </button>
        <button
          v-if="!autoPlaying"
          @click="handleAiAutoPlay"
          :disabled="gameOver"
          class="flex-1 flex items-center justify-center gap-2 bg-teal-500 hover:bg-teal-600 disabled:bg-gray-300 dark:disabled:bg-gray-600 text-white font-semibold py-2 px-3 rounded-lg transition text-sm shadow-sm"
        >
          <PlayIcon class="w-4 h-4" />
          Auto
        </button>
        <button
          v-else
          @click="stopAutoPlay"
          class="flex-1 flex items-center justify-center gap-2 bg-red-500 hover:bg-red-600 text-white font-semibold py-2 px-3 rounded-lg transition text-sm shadow-sm"
        >
          <StopIcon class="w-4 h-4" />
          Stop
        </button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref } from 'vue'
import {
  ArrowPathIcon, PlayIcon, StopIcon,
  ChevronRightIcon, CpuChipIcon, UserIcon,
  Cog6ToothIcon,
} from '@heroicons/vue/24/solid'
import { useGame } from '../composables/useGame'

const { newGame, mode, gameOver, aiStep } = useGame()

const autoPlaying = ref(false)

function toggleMode() {
  mode.value = mode.value === 'human' ? 'ai' : 'human'
}

async function handleAiStep() {
  await aiStep(false)
}

async function handleAiAutoPlay() {
  autoPlaying.value = true
  while (!gameOver.value && autoPlaying.value) {
    const result = await aiStep(false)
    if (!result) break
    await new Promise((r) => setTimeout(r, 150))
  }
  autoPlaying.value = false
}

function stopAutoPlay() {
  autoPlaying.value = false
}
</script>
