import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useGame, board, score, gameOver, gameId } from '../useGame.js'

vi.mock('../useBackend.js', () => ({
  useBackend: () => ({
    apiUrl: (path) => path,
  }),
}))

vi.mock('../useDebug.js', () => ({
  useDebug: () => ({
    log: () => {},
  }),
}))

const { newGame, move } = useGame()

describe('useGame', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    gameOver.value = false
    gameId.value = null
  })

  it('initializes a board with 2 tiles on newGame', async () => {
    global.fetch = vi.fn(() =>
      Promise.resolve({
        json: () =>
          Promise.resolve({
            board: [
              [2, 0, 0, 0],
              [0, 4, 0, 0],
              [0, 0, 0, 0],
              [0, 0, 0, 0],
            ],
            score: 0,
            game_over: false,
            game_id: 'test-1',
            max_tile: 4,
            available_moves: [0, 1, 2, 3],
          }),
      })
    )

    await newGame()
    const tileCount = board.value.flat().filter((v) => v !== 0).length
    expect(tileCount).toBe(2)
    expect(score.value).toBe(0)
    expect(gameOver.value).toBe(false)
    expect(gameId.value).toBe('test-1')
  })

  it('updates score and board on makeMove', async () => {
    global.fetch = vi.fn((url, options) => {
      if (url === '/api/game/new') {
        return Promise.resolve({
          json: () =>
            Promise.resolve({
              board: [
                [2, 0, 0, 0],
                [0, 2, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
              ],
              score: 0,
              game_over: false,
              game_id: 'test-2',
              max_tile: 2,
              available_moves: [0, 1, 2, 3],
            }),
        })
      }
      return Promise.resolve({
        ok: true,
        json: () =>
          Promise.resolve({
            board: [
              [4, 0, 0, 0],
              [0, 0, 0, 2],
              [0, 0, 0, 0],
              [0, 0, 0, 0],
            ],
            score: 10,
            game_over: false,
            max_tile: 4,
            available_moves: [0, 1, 2, 3],
            valid_move: true,
            score_gained: 10,
          }),
      })
    })

    await newGame()
    await move(0)
    expect(score.value).toBe(10)
    expect(board.value[0][0]).toBe(4)
  })

  it('sets gameOver when the game ends', async () => {
    global.fetch = vi.fn((url, options) => {
      if (url === '/api/game/new') {
        return Promise.resolve({
          json: () =>
            Promise.resolve({
              board: [
                [2, 4, 2, 4],
                [4, 2, 4, 2],
                [2, 4, 2, 4],
                [4, 2, 4, 2],
              ],
              score: 100,
              game_over: false,
              game_id: 'test-3',
              max_tile: 4,
              available_moves: [0, 1, 2, 3],
            }),
        })
      }
      return Promise.resolve({
        ok: true,
        json: () =>
          Promise.resolve({
            board: [
              [2, 4, 2, 4],
              [4, 2, 4, 2],
              [2, 4, 2, 4],
              [4, 2, 4, 2],
            ],
            score: 100,
            game_over: true,
            max_tile: 4,
            available_moves: [],
            valid_move: true,
            score_gained: 0,
          }),
      })
    })

    await newGame()
    await move(0)
    expect(gameOver.value).toBe(true)
  })
})
