<script setup lang="ts">
import { ref } from 'vue'
import { AlertTriangle, CheckCircle2, Info, XCircle } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle
} from '@/components/ui/alert-dialog'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Label } from '@/components/ui/label'
import { useVersionStore } from '@/stores/version'
import { useQuestsStore } from '@/stores/quests'
import AppUpdate from '@/components/AppUpdate.vue'
import SettingsSectionCard from './SettingsSectionCard.vue'
import SettingsStatusPanel from './SettingsStatusPanel.vue'
import { Switch } from '@/components/ui/switch'
import { cn } from '@/lib/utils'
import { settingToneClass } from './settingTones'
import { isDebugModeEnabled, persistDebugMode } from '@/utils/debugMode'

const { t } = useI18n()
const versionStore = useVersionStore()
const questsStore = useQuestsStore()

const emit = defineEmits<{
  debugUnlocked: []
  debugDisabled: []
}>()

const debugModeEnabled = ref(isDebugModeEnabled())
const disableDialogOpen = ref(false)
const versionTapCount = ref(0)
const lastTapTime = ref(0)
const showDebugUnlockHint = ref(false)

interface LogoBubble {
  id: number
  style: Record<string, string>
}

const logoBubbles = ref<LogoBubble[]>([])
let bubbleId = 0

function handleVersionTap() {
  if (debugModeEnabled.value) return

  const now = Date.now()
  if (now - lastTapTime.value > 2000) {
    versionTapCount.value = 0
    showDebugUnlockHint.value = false
  }
  lastTapTime.value = now
  versionTapCount.value++

  if (versionTapCount.value >= 4 && versionTapCount.value < 7) {
    showDebugUnlockHint.value = true
  }

  if (versionTapCount.value >= 7) {
    debugModeEnabled.value = true
    persistDebugMode(true)
    versionTapCount.value = 0
    showDebugUnlockHint.value = false
    emit('debugUnlocked')
  }
}

function handleVersionTapWithBubble() {
  const count = 1 + Math.floor(Math.random() * 2)
  for (let i = 0; i < count; i++) {
    bubbleId++
    const drift = (Math.random() - 0.5) * 60
    const rise = 70 + Math.random() * 50
    const scale = 0.7 + Math.random() * 0.6
    const duration = 1100 + Math.random() * 500
    logoBubbles.value.push({
      id: bubbleId,
      style: {
        '--bubble-drift': `${drift}px`,
        '--bubble-rise': `-${rise}px`,
        '--bubble-scale': `${scale}`,
        animationDuration: `${duration}ms`,
        animationDelay: `${i * 80}ms`,
      },
    })
  }
  handleVersionTap()
}

function confirmDisableDebugMode() {
  debugModeEnabled.value = false
  persistDebugMode(false)
  emit('debugDisabled')
}

function removeBubble(id: number) {
  const idx = logoBubbles.value.findIndex(bubble => bubble.id === id)
  if (idx !== -1) logoBubbles.value.splice(idx, 1)
}
</script>

<template>
  <div class="settings-about-grid">
    <AlertDialog :open="disableDialogOpen" @update:open="disableDialogOpen = $event">
      <AlertDialogContent class="max-w-[480px]">
        <AlertDialogHeader>
          <AlertDialogTitle>{{ t('settings.disable_debug_confirm_title') }}</AlertDialogTitle>
          <AlertDialogDescription>{{ t('settings.disable_debug_confirm_desc') }}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{{ t('dialog.cancel') }}</AlertDialogCancel>
          <AlertDialogAction @click="confirmDisableDebugMode">
            {{ t('settings.disable_developer_mode') }}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>

    <SettingsSectionCard
      :title="t('settings.nav_about')"
      :icon="Info"
      tone="primary"
      content-class="space-y-4 text-sm text-muted-foreground"
    >
        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            class="relative min-w-0 select-none rounded-md text-left text-base font-semibold text-foreground transition-transform active:scale-95 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            @click="handleVersionTapWithBubble"
            title="Version Info"
          >
            QuestRunner v{{ versionStore.currentVersion }}
            <img
              v-for="bubble in logoBubbles"
              :key="bubble.id"
              src="/icons/logo.png"
              alt=""
              class="logo-bubble pointer-events-none absolute bottom-0 left-1/2 z-50 -ml-4 h-8 w-8"
              :style="bubble.style"
              @animationend="removeBubble(bubble.id)"
            />
          </button>
          <Badge v-if="versionStore.isPreRelease" variant="outline" :class="cn('gap-1', settingToneClass.warning.badge)">
            {{ t('settings.version_prerelease') }}
          </Badge>
          <Badge v-if="versionStore.isLatest" variant="outline" :class="cn('gap-1', settingToneClass.success.badge)">
            <CheckCircle2 class="h-3 w-3" />
            {{ t('settings.version_latest') }}
          </Badge>
          <span v-else-if="versionStore.isChecking" class="text-xs text-muted-foreground">
            {{ t('settings.version_checking') }}
          </span>
          <Badge v-if="debugModeEnabled" variant="outline" :class="cn('gap-1', settingToneClass.success.badge)">
            <CheckCircle2 class="h-3 w-3" />
            {{ t('settings.debug_already_unlocked') }}
          </Badge>
          <span v-if="!debugModeEnabled && showDebugUnlockHint" class="animate-pulse text-xs font-medium text-primary">
            {{ t('settings.debug_unlock_hint', { steps: 7 - versionTapCount }) }}
          </span>
        </div>

        <p>{{ t('settings.about_desc') }}</p>

        <div v-if="debugModeEnabled" class="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            :class="cn('gap-1', settingToneClass.danger.buttonSoft)"
            @click="disableDialogOpen = true"
          >
            <XCircle class="h-3 w-3" />
            {{ t('settings.disable_developer_mode') }}
          </Button>
        </div>

        <div class="ui-setting rounded-xl border px-4 py-4">
          <div class="flex items-center justify-between gap-3" data-settings-search :data-search-label="t('settings.check_prerelease')" :data-search-description="t('settings.check_prerelease_desc')">
            <div class="space-y-0.5">
              <Label class="text-sm font-medium">{{ t('settings.check_prerelease') }}</Label>
              <p class="text-xs text-muted-foreground">{{ t('settings.check_prerelease_desc') }}</p>
            </div>
            <Switch
              :aria-label="t('settings.check_prerelease')"
              :model-value="versionStore.checkPreRelease"
              :disabled="versionStore.busy"
              @update:model-value="versionStore.setCheckPreRelease"
            />
          </div>
          <div class="mt-4 flex items-center justify-between gap-3">
            <Label class="text-sm font-medium">{{ t('version.auto_download') }}</Label>
            <Switch
              :aria-label="t('version.auto_download')"
              :model-value="versionStore.autoDownload"
              :disabled="versionStore.busy"
              @update:model-value="versionStore.setAutoDownload"
            />
          </div>
          <div v-if="questsStore.platformCapabilities?.os === 'windows'" class="mt-4 flex items-center justify-between gap-3" data-settings-search :data-search-label="t('version.auto_download_on_metered')">
            <Label class="text-sm font-medium">{{ t('version.auto_download_on_metered') }}</Label>
            <Switch
              :aria-label="t('version.auto_download_on_metered')"
              :model-value="versionStore.autoDownloadOnMetered"
              :disabled="versionStore.busy || !versionStore.autoDownload"
              @update:model-value="versionStore.setAutoDownloadOnMetered"
            />
          </div>
        </div>
        <AppUpdate />

        <SettingsStatusPanel tone="warning" :icon="AlertTriangle">
          {{ t('settings.about_warning') }}
        </SettingsStatusPanel>
    </SettingsSectionCard>
  </div>
</template>

<style scoped>
@keyframes logoBubbleRise {
  0% {
    opacity: 0;
    transform: translate(-50%, 0) scale(0.5);
  }
  15% {
    opacity: 1;
  }
  100% {
    opacity: 0;
    transform: translate(calc(-50% + var(--bubble-drift)), var(--bubble-rise)) scale(var(--bubble-scale));
  }
}

.logo-bubble {
  animation-name: logoBubbleRise;
  animation-timing-function: cubic-bezier(0.25, 0.46, 0.45, 0.94);
  animation-fill-mode: forwards;
  filter: drop-shadow(0 2px 6px rgba(0, 0, 0, 0.15));
}
</style>
