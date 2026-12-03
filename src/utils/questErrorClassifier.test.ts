import { describe, expect, it } from 'vitest'
import { classifyQuestError, shouldSkipQueuedQuest } from './questErrorClassifier'

describe('questErrorClassifier', () => {
  it('classifies auth errors and does not skip them', () => {
    expect(classifyQuestError('HTTP 401 Unauthorized')).toBe('auth')
    expect(classifyQuestError('Not logged in')).toBe('auth')
    expect(shouldSkipQueuedQuest('401 Unauthorized')).toBe(false)
  })

  it('classifies terminal errors and watchdog timeouts as skippable', () => {
    expect(classifyQuestError('Failed: 403 Forbidden')).toBe('terminal')
    expect(classifyQuestError('Heartbeat watchdog: Discord did not record any progress within 90s')).toBe('terminal')
    expect(shouldSkipQueuedQuest('404 Not Found')).toBe(true)
  })

  it('classifies transient network/rate-limit errors as retryable', () => {
    expect(classifyQuestError('429 Too Many Requests')).toBe('retryable')
    expect(classifyQuestError('Request timed out')).toBe('retryable')
  })
})
