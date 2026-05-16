<template>
  <div class="flex flex-col items-center gap-5">
    <div class="flex items-center justify-between w-full max-w-[440px]">
      <h1 class="text-5xl font-extrabold text-gray-800 dark:text-gray-100 tracking-tight">2048</h1>
      <div class="flex gap-3">
        <div class="bg-board-bg rounded-lg px-5 py-2 text-center min-w-[90px] shadow-sm">
          <div class="text-xs font-bold text-white/80 uppercase tracking-wider">Score</div>
          <div class="text-2xl font-bold text-white">{{ score }}</div>
        </div>
        <div class="bg-board-bg rounded-lg px-5 py-2 text-center min-w-[90px] shadow-sm">
          <div class="text-xs font-bold text-white/80 uppercase tracking-wider">Best</div>
          <div class="text-2xl font-bold text-white">{{ maxTile }}</div>
        </div>
      </div>
    </div>

    <div
      class="relative bg-board-bg rounded-xl shadow-lg"
      :style="boardStyle"
    >
      <!-- Background cells -->
      <div
        v-for="r in 4"
        :key="'bg-' + r"
      >
        <div
          v-for="c in 4"
          :key="'bg-' + r + '-' + c"
          class="absolute rounded-lg bg-cell-bg/60"
          :style="cellStyle(r - 1, c - 1)"
        />
      </div>
      <!-- Tiles -->
      <GameTile
        v-for="tile in tiles"
        :key="tile.id"
        :value="tile.value"
        :row="tile.row"
        :col="tile.col"
        :cell-size="cellSize"
        :gap="gap"
      />
    </div>

    <div v-if="gameOver" class="text-xl font-bold text-red-500 dark:text-red-400">
      Game Over!
    </div>
    <div v-else class="text-sm text-gray-500 dark:text-gray-400 font-medium">
      {{ mode === 'human' ? 'Use arrow keys to play' : 'AI mode active' }}
    </div>
  </div>
</template>

<script setup>
import { computed, watch, ref } from 'vue'
import GameTile from './GameTile.vue'
import { useGame } from '../composables/useGame'

const { board, score, maxTile, gameOver, mode } = useGame()

const cellSize = 100
const gap = 10
const boardSize = cellSize * 4 + gap * 5

const boardStyle = computed(() => ({
  width: `${boardSize}px`,
  height: `${boardSize}px`,
}))

function cellStyle(row, col) {
  return {
    width: `${cellSize}px`,
    height: `${cellSize}px`,
    top: `${gap + row * (cellSize + gap)}px`,
    left: `${gap + col * (cellSize + gap)}px`,
  }
}

// Track tiles with stable IDs for transitions
let nextId = 0
const tiles = ref([])

watch(board, (newBoard) => {
  const newTiles = []
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      const val = newBoard[r][c]
      if (val !== 0) {
        newTiles.push({ id: nextId++, value: val, row: r, col: c })
      }
    }
  }
  tiles.value = newTiles
}, { deep: true, immediate: true })
</script>
