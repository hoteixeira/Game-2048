<template>
  <div
    class="absolute flex items-center justify-center rounded-md font-bold transition-all duration-150 ease-in-out"
    :class="[tileColor, textColor, textSize]"
    :style="tileStyle"
  >
    {{ value || '' }}
  </div>
</template>

<script setup>
import { computed } from 'vue'

const props = defineProps({
  value: { type: Number, default: 0 },
  row: { type: Number, required: true },
  col: { type: Number, required: true },
  cellSize: { type: Number, default: 100 },
  gap: { type: Number, default: 10 },
})

const TILE_COLORS = {
  0: 'bg-cell-bg',
  2: 'bg-tile-2',
  4: 'bg-tile-4',
  8: 'bg-tile-8',
  16: 'bg-tile-16',
  32: 'bg-tile-32',
  64: 'bg-tile-64',
  128: 'bg-tile-128',
  256: 'bg-tile-256',
  512: 'bg-tile-512',
  1024: 'bg-tile-1024',
  2048: 'bg-tile-2048',
}

const tileColor = computed(() => {
  if (props.value === 0) return 'bg-cell-bg'
  return TILE_COLORS[props.value] || 'bg-tile-super'
})

const textColor = computed(() => {
  if (props.value <= 4) return 'text-gray-700'
  return 'text-white'
})

const textSize = computed(() => {
  if (props.value >= 1024) return 'text-xl'
  if (props.value >= 128) return 'text-2xl'
  return 'text-3xl'
})

const tileStyle = computed(() => ({
  width: `${props.cellSize}px`,
  height: `${props.cellSize}px`,
  top: `${props.gap + props.row * (props.cellSize + props.gap)}px`,
  left: `${props.gap + props.col * (props.cellSize + props.gap)}px`,
}))
</script>
