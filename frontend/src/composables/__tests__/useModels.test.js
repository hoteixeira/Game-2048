import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useModels, models, activeModel, activeModelMeta } from '../useModels.js'

vi.mock('../useDebug.js', () => ({
  useDebug: () => ({ log: () => {} }),
}))

vi.mock('../useBackend.js', () => ({
  useBackend: () => ({ apiUrl: (path) => path }),
}))

describe('useModels', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    models.value = []
    activeModel.value = null
    activeModelMeta.value = null
  })

  it('fetchModels parses response and sets active model', async () => {
    global.fetch = vi.fn(() =>
      Promise.resolve({
        json: () =>
          Promise.resolve({
            models: [
              { name: 'alpha', agent_type: 'expectimax', is_active: false },
              { name: 'beta', agent_type: 'expectimax', is_active: true },
            ],
          }),
      })
    )

    const { fetchModels } = useModels()
    await fetchModels()
    expect(models.value).toHaveLength(2)
    expect(activeModel.value).toBe('beta')
    expect(activeModelMeta.value.name).toBe('beta')
  })

  it('createModel calls fetch with correct body', async () => {
    global.fetch = vi.fn()
      .mockResolvedValueOnce({
        json: async () => ({ name: 'gamma' }),
      })
      .mockResolvedValueOnce({
        json: async () => ({ models: [] }),
      })

    const { createModel } = useModels()
    await createModel('gamma', '', 'expectimax', 3)
    expect(global.fetch).toHaveBeenCalledWith(
      '/api/agent/models',
      expect.objectContaining({
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name: 'gamma',
          description: '',
          agent_type: 'expectimax',
          max_depth: 3,
        }),
      })
    )
  })
})
