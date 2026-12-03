import { describe, expect, it, vi } from 'vitest'
import { playCompletionChime } from './sound'

describe('playCompletionChime', () => {
  it('returns false safely when AudioContext is unavailable', () => {
    expect(playCompletionChime()).toBe(false)
  })

  it('plays a 3-note chime when AudioContext is available', () => {
    const start = vi.fn()
    const stop = vi.fn()
    const connect = vi.fn()
    const close = vi.fn().mockResolvedValue(undefined)
    const setValueAtTime = vi.fn()
    const exponentialRampToValueAtTime = vi.fn()

    class MockAudioContext {
      currentTime = 0
      destination = {}
      createOscillator() {
        return {
          type: 'sine',
          frequency: { setValueAtTime },
          connect,
          start,
          stop,
        }
      }
      createGain() {
        return {
          gain: { setValueAtTime, exponentialRampToValueAtTime },
          connect,
        }
      }
      close = close
    }

    vi.stubGlobal('window', { AudioContext: MockAudioContext })
    expect(playCompletionChime()).toBe(true)
    expect(start).toHaveBeenCalledTimes(3)
    expect(stop).toHaveBeenCalledTimes(3)
    vi.unstubAllGlobals()
  })
})
