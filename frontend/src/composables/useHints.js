import { ref } from 'vue'
import { useBackend } from './useBackend'
import { useDebug } from './useDebug'

const hints = ref([])
const recommendedDirection = ref(-1)
const loading = ref(false)

const { log } = useDebug()

export function useHints() {
  const { apiUrl } = useBackend()

  async function fetchHints(gameId) {
    if (!gameId) return
    loading.value = true
    try {
      const res = await fetch(apiUrl('/api/agent/hint'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ game_id: gameId }),
      })
      const data = await res.json()
      if (data.error) {
        hints.value = []
        recommendedDirection.value = -1
      } else {
        hints.value = data.hints || []
        recommendedDirection.value = data.recommended_direction ?? -1
        // Log useful hint info to debug
        const validHints = hints.value.filter(h => h.valid)
        const best = validHints.reduce((a, b) => (a.heuristic_score > b.heuristic_score ? a : b), validHints[0])
        log('agent', `Hints evaluated — best: ${best?.direction_name || 'none'} (${best?.heuristic_score || 0})`, {
          hints: validHints.map(h => ({ dir: h.direction_name, score: h.heuristic_score, pts: h.move_score })),
        })
      }
    } catch {
      hints.value = []
      recommendedDirection.value = -1
    } finally {
      loading.value = false
    }
  }

  function clearHints() {
    hints.value = []
    recommendedDirection.value = -1
  }

  return {
    hints,
    recommendedDirection,
    loading,
    fetchHints,
    clearHints,
  }
}
