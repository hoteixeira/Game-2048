<template>
  <div
    class="rounded-xl shadow-sm overflow-hidden flex flex-col border border-gray-200 dark:border-gray-700 transition-colors duration-300"
    :class="isDark ? 'bg-gray-900' : 'bg-gray-50'"
    :style="{ height: boxHeight + 'px' }"
  >
    <!-- Header -->
    <div
      class="flex items-center justify-between px-4 py-2 cursor-row-resize select-none transition-colors"
      :class="isDark ? 'bg-gray-800' : 'bg-white border-b border-gray-200'"
      @mousedown="startResize"
    >
      <div class="flex items-center gap-2">
        <CommandLineIcon class="w-4 h-4" :class="isDark ? 'text-green-400' : 'text-green-600'" />
        <span class="text-sm font-mono font-semibold" :class="isDark ? 'text-gray-300' : 'text-gray-700'">Debug Console</span>
        <span class="text-xs" :class="isDark ? 'text-gray-500' : 'text-gray-400'">({{ logs.length }} entries)</span>
      </div>
      <div class="flex items-center gap-2">
        <button
          v-for="cat in categories"
          :key="cat.name"
          @click="toggleFilter(cat.name)"
          :class="[
            'text-xs px-2 py-0.5 rounded font-mono transition',
            activeFilters.has(cat.name)
              ? cat.activeClass
              : isDark ? 'bg-gray-700 text-gray-500' : 'bg-gray-200 text-gray-400'
          ]"
        >
          {{ cat.name }}
        </button>
        <button
          @click="autoScroll = !autoScroll"
          :class="['text-xs px-2 py-0.5 rounded font-mono transition',
            autoScroll
              ? 'bg-blue-600 text-white'
              : isDark ? 'bg-gray-700 text-gray-500' : 'bg-gray-200 text-gray-400']"
        >
          auto↓
        </button>
        <button
          @click="clear"
          :class="['text-xs px-2 py-0.5 rounded font-mono transition',
            isDark
              ? 'bg-gray-700 text-gray-400 hover:bg-red-600 hover:text-white'
              : 'bg-gray-200 text-gray-500 hover:bg-red-500 hover:text-white']"
        >
          clear
        </button>
      </div>
    </div>

    <!-- Log entries -->
    <div
      ref="scrollEl"
      class="flex-1 overflow-y-auto font-mono text-xs p-2 space-y-0.5"
      @scroll="handleScroll"
    >
      <div
        v-for="entry in filteredLogs"
        :key="entry.id"
        class="flex gap-2 px-1 py-0.5 rounded transition-colors"
        :class="isDark ? 'hover:bg-gray-800/50' : 'hover:bg-gray-200/50'"
      >
        <span class="shrink-0" :class="isDark ? 'text-gray-600' : 'text-gray-400'">{{ entry.timestamp }}</span>
        <span :class="categoryColor(entry.category)" class="shrink-0 w-12 text-right">
          [{{ entry.category }}]
        </span>
        <span :class="isDark ? 'text-gray-300' : 'text-gray-700'">{{ entry.message }}</span>
        <span v-if="entry.data" class="truncate" :class="isDark ? 'text-gray-500' : 'text-gray-400'">
          {{ JSON.stringify(entry.data) }}
        </span>
      </div>
      <div v-if="filteredLogs.length === 0" class="text-center py-4" :class="isDark ? 'text-gray-600' : 'text-gray-400'">
        No logs yet. Start a game or training session.
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch, nextTick } from 'vue'
import { CommandLineIcon } from '@heroicons/vue/24/solid'
import { useDebug } from '../composables/useDebug'
import { useTheme } from '../composables/useTheme'

const { logs, clear } = useDebug()
const { theme } = useTheme()
const isDark = computed(() => theme.value === 'dark')

const scrollEl = ref(null)
const autoScroll = ref(true)
const boxHeight = ref(250)

const categories = [
  { name: 'game', activeClass: 'bg-green-700 text-green-200' },
  { name: 'agent', activeClass: 'bg-purple-700 text-purple-200' },
  { name: 'ws', activeClass: 'bg-blue-700 text-blue-200' },
  { name: 'error', activeClass: 'bg-red-700 text-red-200' },
]

const activeFilters = ref(new Set(['game', 'agent', 'ws', 'error']))

function toggleFilter(name) {
  if (activeFilters.value.has(name)) {
    activeFilters.value.delete(name)
  } else {
    activeFilters.value.add(name)
  }
  activeFilters.value = new Set(activeFilters.value) // trigger reactivity
}

const filteredLogs = computed(() =>
  logs.value.filter((l) => activeFilters.value.has(l.category))
)

function categoryColor(cat) {
  const map = {
    game: 'text-green-500',
    agent: 'text-purple-500',
    ws: 'text-blue-500',
    error: 'text-red-500',
  }
  return map[cat] || 'text-gray-500'
}

function handleScroll() {
  if (!scrollEl.value) return
  const el = scrollEl.value
  const atBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 30
  if (!atBottom) autoScroll.value = false
}

watch(filteredLogs, async () => {
  if (autoScroll.value) {
    await nextTick()
    if (scrollEl.value) {
      scrollEl.value.scrollTop = scrollEl.value.scrollHeight
    }
  }
}, { deep: true })

// Resize handle
let startY = 0
let startHeight = 0

function startResize(e) {
  startY = e.clientY
  startHeight = boxHeight.value
  document.addEventListener('mousemove', onResize)
  document.addEventListener('mouseup', stopResize)
}

function onResize(e) {
  const delta = startY - e.clientY
  boxHeight.value = Math.max(100, Math.min(600, startHeight + delta))
}

function stopResize() {
  document.removeEventListener('mousemove', onResize)
  document.removeEventListener('mouseup', stopResize)
}
</script>
