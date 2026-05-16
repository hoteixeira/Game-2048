<template>
  <div class="bg-white dark:bg-gray-800 rounded-xl shadow-sm p-4 w-full border border-gray-100 dark:border-gray-700 transition-colors duration-300">
    <h2 class="text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wider mb-3 flex items-center gap-2">
      <LightBulbIcon class="w-4 h-4 text-amber-500" />
      AI Suggestion
    </h2>

    <div v-if="loading" class="text-xs text-gray-400 dark:text-gray-500 text-center py-2">
      Calculating...
    </div>

    <div v-else-if="hints.length === 0" class="text-xs text-gray-400 dark:text-gray-500 text-center py-2">
      Start a game to see AI suggestions
    </div>

    <div v-else class="space-y-2">
      <div
        v-for="hint in hints"
        :key="hint.direction"
        class="flex items-center justify-between rounded-lg px-3 py-2 text-sm min-h-[52px]"
        :class="hintCardClass(hint)"
      >
        <div class="flex items-center gap-2">
          <ArrowUpIcon v-if="hint.direction === 0" class="w-4 h-4" />
          <ArrowRightIcon v-else-if="hint.direction === 1" class="w-4 h-4" />
          <ArrowDownIcon v-else-if="hint.direction === 2" class="w-4 h-4" />
          <ArrowLeftIcon v-else class="w-4 h-4" />
          <span class="font-medium capitalize">{{ hint.direction_name }}</span>
        </div>
        <div class="text-right">
          <div v-if="hint.valid" class="font-bold tabular-nums">
            {{ hint.heuristic_score }}
          </div>
          <div v-else class="text-xs opacity-60">invalid</div>
          <div v-if="hint.valid && hint.move_score > 0" class="text-[10px] opacity-70">
            +{{ hint.move_score }} pts
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import {
  LightBulbIcon,
  ArrowUpIcon,
  ArrowRightIcon,
  ArrowDownIcon,
  ArrowLeftIcon,
} from '@heroicons/vue/24/solid'
import { useHints } from '../composables/useHints'

const { hints, recommendedDirection, loading } = useHints()

function hintCardClass(hint) {
  if (!hint.valid) {
    return 'bg-gray-100 dark:bg-gray-700/50 text-gray-400 dark:text-gray-500'
  }
  if (hint.direction === recommendedDirection.value) {
    return 'bg-emerald-50 dark:bg-emerald-900/20 text-emerald-700 dark:text-emerald-400 border border-emerald-200 dark:border-emerald-800'
  }
  return 'bg-gray-50 dark:bg-gray-700/30 text-gray-700 dark:text-gray-300'
}
</script>
