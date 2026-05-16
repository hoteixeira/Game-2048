import { ref } from 'vue'
import { useDebug } from './useDebug'
import { useBackend } from './useBackend'

const models = ref([])
const activeModel = ref(null)
const activeModelMeta = ref(null)

const { log } = useDebug()

export function useModels() {
  const { apiUrl } = useBackend()

  async function fetchModels() {
    try {
      const res = await fetch(apiUrl('/api/agent/models'))
      const data = await res.json()
      models.value = data.models || []
      const active = models.value.find((m) => m.is_active)
      if (active) {
        activeModel.value = active.name
        activeModelMeta.value = active
      }
    } catch (err) {
      log('error', `Failed to fetch models: ${err.message}`)
    }
  }

  async function createModel(name, description = '', agentType = 'expectimax', maxDepth = 3) {
    try {
      const res = await fetch(apiUrl('/api/agent/models'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name, description, agent_type: agentType, max_depth: maxDepth }),
      })
      const data = await res.json()
      if (data.error) {
        log('error', data.error)
        return null
      }
      log('agent', `Model "${name}" created`)
      await fetchModels()
      return data
    } catch (err) {
      log('error', `Failed to create model: ${err.message}`)
      return null
    }
  }

  async function selectModel(name) {
    try {
      const res = await fetch(apiUrl(`/api/agent/models/${encodeURIComponent(name)}/select`), {
        method: 'POST',
      })
      const data = await res.json()
      if (data.error) {
        log('error', data.error)
        return
      }
      activeModel.value = name
      activeModelMeta.value = data
      log('agent', `Model "${name}" selected`, {
        best_score: data.best_score,
        best_max_tile: data.best_max_tile,
      })
      await fetchModels()
    } catch (err) {
      log('error', `Failed to select model: ${err.message}`)
    }
  }

  async function deleteModel(name) {
    try {
      const res = await fetch(apiUrl(`/api/agent/models/${encodeURIComponent(name)}`), {
        method: 'DELETE',
      })
      const data = await res.json()
      if (data.error) {
        log('error', data.error)
        return
      }
      if (activeModel.value === name) {
        activeModel.value = null
        activeModelMeta.value = null
      }
      log('agent', `Model "${name}" deleted`)
      await fetchModels()
    } catch (err) {
      log('error', `Failed to delete model: ${err.message}`)
    }
  }

  async function refreshActiveModel() {
    if (!activeModel.value) return
    try {
      const res = await fetch(apiUrl(`/api/agent/models/${encodeURIComponent(activeModel.value)}`))
      const data = await res.json()
      if (!data.error) {
        activeModelMeta.value = data
      }
    } catch (err) {
      // Falha silenciosa para refresh em segundo plano
    }
  }

  async function saveActiveModel() {
    try {
      await fetch(apiUrl('/api/agent/models/save'), { method: 'POST' })
      log('agent', 'Model saved')
      await refreshActiveModel()
    } catch (err) {
      log('error', `Failed to save model: ${err.message}`)
    }
  }

  return {
    models, activeModel, activeModelMeta,
    fetchModels, createModel, selectModel, deleteModel,
    refreshActiveModel, saveActiveModel,
  }
}

export { models, activeModel, activeModelMeta }
