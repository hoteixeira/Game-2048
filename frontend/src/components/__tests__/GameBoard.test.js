import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import GameBoard from '../GameBoard.vue'
import { useGame, board } from '../../composables/useGame.js'

describe('GameBoard', () => {
  it('mounts with a sample board and renders tiles', () => {
    board.value = [
      [2, 0, 0, 0],
      [0, 4, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
    ]

    const wrapper = mount(GameBoard)
    const tileComponents = wrapper.findAllComponents({ name: 'GameTile' })
    expect(tileComponents.length).toBe(2)
  })

  it('renders no tiles when board is empty', () => {
    board.value = [
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
    ]

    const wrapper = mount(GameBoard)
    const tileComponents = wrapper.findAllComponents({ name: 'GameTile' })
    expect(tileComponents.length).toBe(0)
  })
})
