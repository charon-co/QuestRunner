<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Bug, Gamepad2, Globe2, LayoutDashboard, PanelLeftClose, PanelLeftOpen, Settings2, Terminal } from 'lucide-vue-next'
import IconTooltip from './IconTooltip.vue'
import AppRailSequence from './AppRailSequence.vue'
import { useQuestsStore } from '@/stores/quests'

export type AppTab = 'home' | 'global' | 'game' | 'console' | 'settings' | 'debug'
const props = defineProps<{ current: AppTab; debugEnabled: boolean; consoleEnabled: boolean; suspended?: boolean; collapsed?: boolean }>()
const emit = defineEmits<{ navigate: [tab: AppTab]; 'toggle-collapse': [] }>()
const { t } = useI18n()
const questsStore = useQuestsStore()

const actionableCount = computed(() => {
  const now = Date.now()
  return questsStore.quests.filter(q => {
    const exp = q.config.expires_at ? Date.parse(q.config.expires_at) : Infinity
    if (exp <= now) return false
    const completed = !!q.user_status?.completed_at
    const claimed = !!q.user_status?.claimed_at
    return !completed || !claimed
  }).length
})

const activeQuestName = computed(() => {
  if (!questsStore.activeQuestId) return null
  return questsStore.quests.find(q => q.id === questsStore.activeQuestId)?.config.messages.quest_name ?? questsStore.activeQuestId
})

const livePercent = computed(() => Math.floor(Math.min(100, Math.max(questsStore.activeQuestProgress, questsStore.localProgress))))

const items = computed(() => [
  { key: 'home' as const, label: 'nav.home', icon: LayoutDashboard, badge: actionableCount.value > 0 ? actionableCount.value : null },
  { key: 'game' as const, label: 'nav.game_simulator', icon: Gamepad2, badge: null },
  { key: 'global' as const, label: 'nav.global_quests', icon: Globe2, badge: null },
  ...(props.consoleEnabled ? [{ key: 'console' as const, label: 'nav.discord_console', icon: Terminal, badge: null }] : []),
  ...(props.debugEnabled ? [{ key: 'debug' as const, label: 'nav.debug', icon: Bug, badge: null }] : []),
])
</script>

<template>
  <nav class="app-rail-navigation" :aria-label="t('general.title')">
    <div v-if="!collapsed" class="hidden md:flex items-center justify-between px-2 pt-0.5 pb-1">
      <span class="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted-foreground/80">Menu</span>
      <button
        type="button"
        class="inline-flex h-6 w-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-muted/70 hover:text-foreground"
        aria-label="Collapse sidebar"
        @click="emit('toggle-collapse')"
      >
        <PanelLeftClose class="h-3.5 w-3.5" />
      </button>
    </div>
    <div v-else class="hidden md:flex justify-center pb-1">
      <button
        type="button"
        class="inline-flex h-7 w-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-muted/70 hover:text-foreground"
        aria-label="Expand sidebar"
        @click="emit('toggle-collapse')"
      >
        <PanelLeftOpen class="h-3.5 w-3.5" />
      </button>
    </div>

    <div class="app-primary-links">
      <AppRailSequence class="app-primary-link-items">
        <div v-for="item in items" :key="item.key" class="app-rail-sequence-item app-rail-link-item">
          <IconTooltip :label="t(item.label)" side="bottom" :disabled="suspended">
            <button
              type="button"
              :aria-label="t(item.label)"
              :aria-current="current === item.key ? 'page' : undefined"
              :class="['app-rail-button app-nav-tab-button', current === item.key && 'app-rail-button-active']"
              @click="emit('navigate', item.key)"
            >
              <span
                :class="[
                  'inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-lg transition-colors',
                  current === item.key ? 'bg-primary/15 text-primary' : 'bg-muted/50 text-muted-foreground',
                ]"
              >
                <component :is="item.icon" class="h-4 w-4" :stroke-width="1.8" aria-hidden="true" />
              </span>
              <span v-if="!collapsed" class="hidden md:inline flex-1 truncate text-left text-xs font-medium whitespace-nowrap">{{ t(item.label) }}</span>
              <span
                v-if="!collapsed && item.badge !== null"
                class="hidden md:inline-flex min-w-5 items-center justify-center rounded-full bg-primary/15 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-primary"
              >
                {{ item.badge }}
              </span>
            </button>
          </IconTooltip>
        </div>
      </AppRailSequence>

      <div v-if="!collapsed" class="mt-4 hidden md:block">
        <div class="rounded-xl border border-border/50 bg-background/45 p-3 space-y-2">
          <div class="flex items-center justify-between">
            <span class="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">
              <span
                class="h-1.5 w-1.5 rounded-full"
                :class="activeQuestName ? 'bg-emerald-400 animate-pulse' : (questsStore.cdpAvailable ? 'bg-sky-400' : 'bg-muted-foreground/50')"
              />
              {{ activeQuestName ? 'Running' : 'Status' }}
            </span>
            <span class="rounded bg-primary/12 px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase text-primary">
              {{ questsStore.gameQuestMode }}
            </span>
          </div>
          <template v-if="activeQuestName">
            <div class="truncate text-xs font-medium text-foreground">{{ activeQuestName }}</div>
            <div class="h-1.5 w-full overflow-hidden rounded-full bg-secondary">
              <div class="h-full rounded-full bg-primary transition-all duration-300" :style="{ width: `${livePercent}%` }" />
            </div>
            <div class="flex justify-between font-mono text-[10px] text-muted-foreground">
              <span>{{ livePercent }}%</span>
              <span>{{ questsStore.cdpAvailable ? 'CDP Ready' : 'Local' }}</span>
            </div>
          </template>
          <template v-else>
            <div class="text-[11px] text-muted-foreground">
              {{ questsStore.cdpAvailable ? 'CDP connected & ready' : 'Runner idle · Ready' }}
            </div>
          </template>
        </div>
      </div>
    </div>
    <span class="app-rail-divider app-rail-navigation-divider" aria-hidden="true" />
    <div class="app-rail-bottom-tools">
      <div v-if="!collapsed" class="hidden md:block px-2 text-[10px] font-semibold uppercase tracking-[0.14em] text-muted-foreground/80">System</div>
      <slot />
      <IconTooltip :label="t('nav.settings')" side="bottom" :disabled="suspended">
        <button type="button" :aria-label="t('nav.settings')" :aria-current="current === 'settings' ? 'page' : undefined" :class="['app-rail-button app-nav-tab-button', current === 'settings' && 'app-rail-button-active']" @click="emit('navigate', 'settings')">
          <span
            :class="[
              'inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-lg transition-colors',
              current === 'settings' ? 'bg-primary/15 text-primary' : 'bg-muted/50 text-muted-foreground',
            ]"
          >
            <Settings2 class="h-4 w-4" :stroke-width="1.8" aria-hidden="true" />
          </span>
          <span v-if="!collapsed" class="hidden md:inline flex-1 text-left text-xs font-medium whitespace-nowrap">{{ t('nav.settings') }}</span>
        </button>
      </IconTooltip>
    </div>
  </nav>
</template>
