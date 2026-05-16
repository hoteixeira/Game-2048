import { describe, it, expect, beforeEach } from 'vitest'
import { useBackend, selectedBackend, BACKENDS } from '../useBackend.js'

describe('useBackend', () => {
  beforeEach(() => {
    selectedBackend.value = 'python'
    localStorage.clear()
  })

  it('returns correct apiUrl for Python backend', () => {
    const { apiUrl } = useBackend()
    expect(apiUrl('/api/game')).toBe('/api/game')
  })

  it('returns correct apiUrl for Rust backend', () => {
    const { apiUrl, selectBackend } = useBackend()
    selectBackend('rust')
    expect(apiUrl('/api/game')).toBe('/v2/api/game')
  })

  it('persists selected backend to localStorage', () => {
    const { selectBackend } = useBackend()
    selectBackend('rust')
    expect(localStorage.getItem('selected_backend')).toBe('rust')
  })

  it('exposes BACKENDS metadata', () => {
    expect(BACKENDS).toHaveLength(2)
    expect(BACKENDS.map((b) => b.id)).toContain('python')
    expect(BACKENDS.map((b) => b.id)).toContain('rust')
  })
})
