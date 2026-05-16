import { ref } from 'vue'
import { useDebug } from './useDebug'
import { useModels } from './useModels'
import { useBackend } from './useBackend'

const training = ref(false)
const currentEpisode = ref(0)
const totalEpisodes = ref(0)
const epsilon = ref(1.0)
const recentAvgScore = ref(0)
const recentMaxTile = ref(0)
const recentAvgLoss = ref(0)
const metricsHistory = ref([])
const totalTrainedEpisodes = ref(0)

const { log } = useDebug()

let ws = null
let pingInterval = null

export function useAgent() {
  const { apiUrl, wsUrl } = useBackend()

  function connectWs() {
    if (ws && ws.readyState <= 1) return

    return new Promise((resolve) => {
      ws = new WebSocket(wsUrl('/ws/training'))

      ws.onopen = () => {
        log('ws', 'WebSocket connected')
        pingInterval = setInterval(() => {
          if (ws && ws.readyState === WebSocket.OPEN) {
            ws.send('ping')
          }
        }, 30000)
        resolve()
      }

      ws.onclose = () => {
        log('ws', 'WebSocket disconnected')
        if (pingInterval) {
          clearInterval(pingInterval)
          pingInterval = null
        }
      }

      ws.onerror = () => {
        log('error', 'WebSocket error')
        resolve()
      }

      ws.onmessage = (event) => {
        if (event.data === 'pong') return
        try {
          const data = JSON.parse(event.data)
          if (data.type === 'training_update') {
            currentEpisode.value = data.episode
            totalEpisodes.value = data.total_episodes
            epsilon.value = data.epsilon ?? epsilon.value
            metricsHistory.value.push({
              episode: data.episode,
              score: data.score,
              max_tile: data.max_tile,
              avg_loss: data.avg_loss,
              moves: data.moves,
            })
            if (metricsHistory.value.length > 500) {
              metricsHistory.value.splice(0, metricsHistory.value.length - 500)
            }
            if (data.episode % 10 === 0) {
              log('agent', `Ep ${data.episode}/${data.total_episodes} | Score: ${data.score} | Max: ${data.max_tile} | Loss: ${(data.avg_loss ?? 0).toFixed(4)} | \u03B5: ${(data.epsilon ?? 0).toFixed(4)}`)
            }
          } else if (data.type === 'training_complete') {
            training.value = false
            log('agent', 'Training complete!')
            fetchStatus()
            const { refreshActiveModel } = useModels()
            refreshActiveModel()
          }
        } catch (err) {
          log('error', `Failed to parse WS message: ${err.message}`)
        }
      }

      setTimeout(resolve, 2000)
    })
  }

  function disconnectWs() {
    if (pingInterval) {
      clearInterval(pingInterval)
      pingInterval = null
    }
    if (ws) {
      ws.close()
      ws = null
    }
  }

  async function fetchStatus() {
    try {
      const res = await fetch(apiUrl('/api/agent/status'))
      const data = await res.json()
      training.value = data.training ?? false
      currentEpisode.value = data.current_episode ?? 0
      totalEpisodes.value = data.total_episodes ?? 0
      epsilon.value = data.epsilon ?? epsilon.value
      recentAvgScore.value = data.recent_avg_score ?? 0
      recentMaxTile.value = data.recent_max_tile ?? 0
      recentAvgLoss.value = data.recent_avg_loss ?? 0
      totalTrainedEpisodes.value = data.total_trained_episodes ?? 0
    } catch (err) {
      log('error', `Status fetch failed: ${err.message}`)
    }
  }

  async function startTraining(numEpisodes) {
    await connectWs()
    try {
      const res = await fetch(apiUrl('/api/agent/train'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ num_episodes: numEpisodes }),
      })
      const data = await res.json()
      if (data.error) {
        log('error', data.error)
        return
      }
      training.value = true
      log('agent', `Training started: ${numEpisodes} episodes`)
    } catch (err) {
      log('error', `Failed to start training: ${err.message}`)
    }
  }

  async function stopTraining() {
    try {
      await fetch(apiUrl('/api/agent/stop'), { method: 'POST' })
      training.value = false
      log('agent', 'Training stopped')
    } catch (err) {
      log('error', `Failed to stop training: ${err.message}`)
    }
  }

  return {
    training, currentEpisode, totalEpisodes, epsilon,
    recentAvgScore, recentMaxTile, recentAvgLoss,
    metricsHistory, totalTrainedEpisodes,
    startTraining, stopTraining, fetchStatus, connectWs, disconnectWs,
  }
}
