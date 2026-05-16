import { ref } from 'vue'
import { useDebug } from './useDebug'
import { useBackend } from './useBackend'

const board = ref(Array(4).fill(null).map(() => Array(4).fill(0)))
const score = ref(0)
const gameOver = ref(false)
const gameId = ref(null)
const maxTile = ref(0)
const availableMoves = ref([])
const mode = ref('human') // 'human' | 'ai'

const DIRECTION_NAMES = { 0: 'up', 1: 'right', 2: 'down', 3: 'left' }
const KEY_MAP = { ArrowUp: 0, ArrowRight: 1, ArrowDown: 2, ArrowLeft: 3 }

const { log } = useDebug()

let moveInProgress = false

export function useGame() {
  const { apiUrl } = useBackend()

  async function newGame() {
    try {
      const res = await fetch(apiUrl('/api/game/new'), { method: 'POST' })
      const data = await res.json()
      board.value = data.board
      score.value = data.score
      gameOver.value = data.game_over
      gameId.value = data.game_id
      maxTile.value = data.max_tile
      availableMoves.value = data.available_moves
      moveInProgress = false
      log('game', 'New game started', { game_id: data.game_id, board: data.board, available: data.available_moves })
    } catch (err) {
      log('error', `Failed to create game: ${err.message}`)
    }
  }

  async function move(direction) {
    if (gameOver.value || !gameId.value || moveInProgress) return
    moveInProgress = true
    try {
      const res = await fetch(apiUrl('/api/game/move'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ game_id: gameId.value, direction }),
      })
      if (!res.ok) {
        log('error', `Move request failed: ${res.status}`)
        return
      }
      const data = await res.json()
      if (data.error) return
      board.value = data.board
      score.value = data.score
      gameOver.value = data.game_over
      maxTile.value = data.max_tile
      availableMoves.value = data.available_moves
      if (data.valid_move) {
        log('game', `Move: ${DIRECTION_NAMES[direction]}, +${data.score_gained}`, {
          score: data.score,
          max_tile: data.max_tile,
          available: data.available_moves,
          board: data.board,
        })
      }
      if (data.game_over) {
        log('game', `Game over! Final score: ${data.score}, Max tile: ${data.max_tile}`, {
          board: data.board,
        })
      }
    } catch (err) {
      log('error', `Move failed: ${err.message}`)
    } finally {
      moveInProgress = false
    }
  }

  function handleKeydown(e) {
    if (mode.value !== 'human') return
    const direction = KEY_MAP[e.key]
    if (direction !== undefined) {
      e.preventDefault()
      move(direction)
    }
  }

  async function aiStep(onlineLearn = false) {
    if (!gameId.value || gameOver.value) return null
    try {
      const res = await fetch(apiUrl('/api/agent/step'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          game_id: gameId.value,
          online_learn: onlineLearn,
        }),
      })
      if (!res.ok) {
        log('error', `AI step request failed: ${res.status}`)
        return null
      }
      const data = await res.json()
      if (data.error) {
        gameOver.value = true
        log('agent', `AI: no valid moves - game over`)
        return null
      }
      board.value = data.board
      score.value = data.score
      gameOver.value = data.game_over
      maxTile.value = data.max_tile
      availableMoves.value = data.available_moves

      const debugInfo = {
        heuristic: data.expected_heuristic,
        score: data.score,
        max_tile: data.max_tile,
        available: data.available_moves,
      }
      if (data.online_loss !== undefined && data.online_loss !== null) {
        debugInfo.loss = data.online_loss
        debugInfo.buffer = data.replay_buffer_size
      }
      log('agent', `AI move: ${data.action_name}, +${data.score_gained}${onlineLearn ? ' [learning]' : ''}`, debugInfo)
      return data
    } catch (err) {
      log('error', `AI step failed: ${err.message}`)
      return null
    }
  }

  return {
    board, score, gameOver, gameId, maxTile, availableMoves, mode,
    newGame, move, handleKeydown, aiStep,
    DIRECTION_NAMES, KEY_MAP,
  }
}

export { board, score, gameOver, gameId }
