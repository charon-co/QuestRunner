export type QuestErrorKind = 'auth' | 'retryable' | 'terminal' | 'unknown'

const RETRYABLE_CODES = /\b(408|425|429|500|502|503|504)\b/
const TERMINAL_CODES = /\b(403|404|410)\b/
const AUTH_CODES = /\b401\b/

export function classifyQuestError(error: unknown): QuestErrorKind {
  const text = String(error ?? '').toLowerCase()
  if (AUTH_CODES.test(text) || text.includes('not logged in') || text.includes('unauthorized')) {
    return 'auth'
  }
  if (
    TERMINAL_CODES.test(text) ||
    text.includes('watchdog') ||
    text.includes('expired') ||
    text.includes('ineligible') ||
    text.includes('forbidden')
  ) {
    return 'terminal'
  }
  if (
    RETRYABLE_CODES.test(text) ||
    text.includes('timed out') ||
    text.includes('timeout') ||
    text.includes('connection')
  ) {
    return 'retryable'
  }
  return 'unknown'
}

export function shouldSkipQueuedQuest(error: unknown): boolean {
  const kind = classifyQuestError(error)
  return kind !== 'auth'
}
