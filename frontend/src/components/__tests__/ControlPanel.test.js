import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import ControlPanel from '../ControlPanel.vue'

describe('ControlPanel', () => {
  it('renders the New Game button', () => {
    const wrapper = mount(ControlPanel)
    expect(wrapper.text()).toContain('New Game')
  })

  it('toggles AI mode when the mode button is clicked', async () => {
    const wrapper = mount(ControlPanel)
    const buttons = wrapper.findAll('button')
    const modeButton = buttons.find((b) => b.text().includes('Human Mode'))
    expect(modeButton).toBeTruthy()
    await modeButton.trigger('click')
    expect(wrapper.text()).toContain('AI Mode')
    expect(wrapper.text()).toContain('Step')
    expect(wrapper.text()).toContain('Auto')
  })
})
