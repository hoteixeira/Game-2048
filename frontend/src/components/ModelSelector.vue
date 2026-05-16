<template>
  <div class="bg-white dark:bg-gray-800 rounded-xl shadow-sm p-5 space-y-4 w-full border border-gray-100 dark:border-gray-700 transition-colors duration-300">
    <h2 class="text-lg font-bold text-gray-700 dark:text-gray-200 flex items-center gap-2">
      <CubeIcon class="w-5 h-5" />
      Models
    </h2>

    <!-- Model select dropdown -->
    <div class="space-y-2">
      <div class="flex gap-2">
        <select
          v-model="selectedModelName"
          @change="handleSelect"
          class="flex-1 border border-gray-300 dark:border-gray-600 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-400 focus:outline-none bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 transition-colors"
        >
          <option value="" disabled>Select a model...</option>
          <option v-for="m in models" :key="m.name" :value="m.name">
            {{ m.name }}
            [search]
            {{ m.is_active ? '(active)' : '' }}
          </option>
        </select>
        <button
          @click="showCreate = !showCreate"
          class="bg-green-500 hover:bg-green-600 text-white p-2 rounded-lg transition shadow-sm"
          title="Create new model"
        >
          <PlusIcon class="w-4 h-4" />
        </button>
      </div>

      <!-- Create form -->
      <div v-if="showCreate" class="space-y-2">
        <div class="flex gap-2">
          <input
            v-model="newModelName"
            type="text"
            class="flex-1 border border-gray-300 dark:border-gray-600 rounded-lg px-3 py-1.5 text-sm focus:ring-2 focus:ring-green-400 focus:outline-none bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 transition-colors"
            placeholder="Model name"
            @keyup.enter="handleCreate"
          />
          <button
            @click="handleCreate"
            :disabled="!newModelName.trim()"
            class="bg-green-500 hover:bg-green-600 disabled:bg-gray-300 dark:disabled:bg-gray-600 text-white text-sm px-3 py-1.5 rounded-lg transition shadow-sm"
          >
            Create
          </button>
        </div>
        <div class="flex gap-2 items-center">
          <select
            v-model="newAgentType"
            class="flex-1 border border-gray-300 dark:border-gray-600 rounded-lg px-3 py-1.5 text-sm focus:ring-2 focus:ring-green-400 focus:outline-none bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 transition-colors"
          >
            <option value="expectimax">Expectimax (search)</option>
          </select>
          <select
            v-model.number="newMaxDepth"
            class="w-24 border border-gray-300 dark:border-gray-600 rounded-lg px-3 py-1.5 text-sm focus:ring-2 focus:ring-green-400 focus:outline-none bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 transition-colors"
          >
            <option :value="2">Depth 2</option>
            <option :value="3">Depth 3</option>
            <option :value="4">Depth 4</option>
          </select>
        </div>
      </div>
    </div>

    <!-- Active model info -->
    <div v-if="activeModelMeta" class="border-t border-gray-100 dark:border-gray-700 pt-3 space-y-2">
      <div class="flex items-center justify-between">
        <h3 class="text-sm font-semibold text-gray-600 dark:text-gray-300 flex items-center gap-1.5">
          {{ activeModelMeta.name }}
          <span class="text-[10px] font-medium px-1.5 py-0.5 rounded-full bg-emerald-100 dark:bg-emerald-900/40 text-emerald-700 dark:text-emerald-400">
            search
          </span>
        </h3>
        <div class="flex gap-1">
          <button
            @click="saveActiveModel"
            class="text-xs bg-blue-100 dark:bg-blue-900/30 hover:bg-blue-200 dark:hover:bg-blue-900/50 text-blue-700 dark:text-blue-400 px-2 py-1 rounded transition"
            title="Save model"
          >
            <ArrowDownTrayIcon class="w-3.5 h-3.5" />
          </button>
          <button
            @click="handleDelete"
            class="text-xs bg-red-100 dark:bg-red-900/30 hover:bg-red-200 dark:hover:bg-red-900/50 text-red-700 dark:text-red-400 px-2 py-1 rounded transition"
            title="Delete model"
          >
            <TrashIcon class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <!-- Metrics grid -->
      <div class="grid grid-cols-2 gap-2 text-xs">
        <div class="bg-emerald-50 dark:bg-emerald-900/20 rounded-lg p-2 text-center">
          <div class="text-gray-500 dark:text-gray-400 uppercase">Depth</div>
          <div class="text-lg font-bold text-emerald-700 dark:text-emerald-400">{{ activeModelMeta.hyperparameters?.max_depth || 3 }}</div>
        </div>
        <div class="bg-blue-50 dark:bg-blue-900/20 rounded-lg p-2 text-center">
          <div class="text-gray-500 dark:text-gray-400 uppercase">Games</div>
          <div class="text-lg font-bold text-blue-700 dark:text-blue-400">{{ activeModelMeta.total_games_played || 0 }}</div>
        </div>
        <div class="bg-green-50 dark:bg-green-900/20 rounded-lg p-2 text-center">
          <div class="text-gray-500 dark:text-gray-400 uppercase">Best Score</div>
          <div class="text-lg font-bold text-green-700 dark:text-green-400">{{ activeModelMeta.best_score }}</div>
        </div>
        <div class="bg-amber-50 dark:bg-amber-900/20 rounded-lg p-2 text-center">
          <div class="text-gray-500 dark:text-gray-400 uppercase">Best Tile</div>
          <div class="text-lg font-bold text-amber-700 dark:text-amber-400">{{ activeModelMeta.best_max_tile }}</div>
        </div>
      </div>

      <!-- Extra details -->
      <div class="text-xs text-gray-400 dark:text-gray-500 space-y-0.5">
        <div>Games played: {{ activeModelMeta.total_games_played || 0 }}</div>
        <div>Updated: {{ formatDate(activeModelMeta.updated_at) }}</div>
      </div>

      <!-- Training history sparkline -->
      <div v-if="activeModelMeta.training_history?.length > 1" class="mt-2">
        <div class="text-xs text-gray-500 dark:text-gray-400 mb-1">Training Sessions</div>
        <div class="bg-gray-50 dark:bg-gray-700/50 rounded-lg p-1.5 h-16 flex items-end gap-px overflow-hidden">
          <div
            v-for="(s, i) in sessionChartData"
            :key="i"
            class="bg-indigo-400 dark:bg-indigo-500 hover:bg-indigo-500 dark:hover:bg-indigo-400 rounded-t-sm transition-colors flex-1 min-w-[3px]"
            :style="{ height: `${s.height}%` }"
            :title="`Avg: ${s.avg_score} | Best: ${s.best_score}`"
          />
        </div>
      </div>
    </div>

    <!-- No model selected -->
    <div v-else class="text-xs text-gray-400 dark:text-gray-500 text-center py-2">
      Create and select a model to start
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import {
  CubeIcon, PlusIcon, TrashIcon, ArrowDownTrayIcon,
} from '@heroicons/vue/24/solid'
import { useModels } from '../composables/useModels'

const {
  models, activeModel, activeModelMeta,
  fetchModels, createModel, selectModel, deleteModel,
  saveActiveModel,
} = useModels()

const selectedModelName = ref('')
const showCreate = ref(false)
const newModelName = ref('')
const newAgentType = ref('expectimax')
const newMaxDepth = ref(3)

onMounted(async () => {
  await fetchModels()
  if (activeModel.value) {
    selectedModelName.value = activeModel.value
  }
})

async function handleSelect() {
  if (selectedModelName.value) {
    await selectModel(selectedModelName.value)
  }
}

async function handleCreate() {
  const name = newModelName.value.trim()
  if (!name) return
  const result = await createModel(name, '', newAgentType.value, newMaxDepth.value)
  if (result && !result.error) {
    newModelName.value = ''
    showCreate.value = false
    newAgentType.value = 'expectimax'
    newMaxDepth.value = 3
    selectedModelName.value = name
    await selectModel(name)
  }
}

async function handleDelete() {
  if (!activeModel.value) return
  if (!confirm(`Delete model "${activeModel.value}"?`)) return
  await deleteModel(activeModel.value)
  selectedModelName.value = ''
}

function formatDate(iso) {
  if (!iso) return 'N/A'
  return new Date(iso).toLocaleString()
}

const sessionChartData = computed(() => {
  const history = activeModelMeta.value?.training_history || []
  if (history.length < 1) return []
  const maxScore = Math.max(...history.map((s) => s.avg_score), 1)
  return history.map((s) => ({
    height: Math.max((s.avg_score / maxScore) * 100, 3),
    avg_score: Math.round(s.avg_score),
    best_score: s.best_score,
  }))
})
</script>
