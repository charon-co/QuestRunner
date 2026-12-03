<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Check, Link2, Loader2, Play, Wifi, WifiOff } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { useQuestsStore } from '@/stores/quests'
import {
  checkCdpStatus,
  createDiscordCdpLauncherShortcut,
  enableDiscordDevtools,
  getDiscordDevtoolsStatus,
  getOAuthRelayStatus,
  listRunningDesktopCdpSessions,
  launchDesktopClientCdp,
  restartDiscordCdp,
  startOAuthRelay,
  stopOAuthRelay,
} from '@/api/tauri'
import { desktopClientArgForProvider, useDesktopClientState } from '@/composables/desktopClientState'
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
import AdvancedDisclosure from './AdvancedDisclosure.vue'
import SettingsSectionCard from './SettingsSectionCard.vue'
import SettingsStatusPanel from './SettingsStatusPanel.vue'
import { cn } from '@/lib/utils'
import { settingToneClass, type SettingsTone } from './settingTones'
import DesktopClientPicker from './DesktopClientPicker.vue'
import {
  findCurrentCdpOwnerSession,
  selectionForCurrentCdpOwner,
} from '@/components/auth/loginFlow'
import { commandErrorMessage } from '@/utils/commandError'
import { useSuperPropertiesDiagnostics } from '@/composables/superPropertiesDiagnostics'
import {
  clearCdpLaunchError,
  invalidCdpPortError,
  recordCdpLaunchError,
} from '@/composables/cdpDiagnostics'

const { t } = useI18n()
const questsStore = useQuestsStore()
const clients = useDesktopClientState()

const cdpStatus = computed(() => ({
  connected: clients.state.value?.endpoint.status === 'discordReady',
  target_title: clients.state.value?.endpoint.targetTitle ?? null,
  error: clients.error.value,
}))
const cdpChecking = ref(false)

// Dynamic button label: show "Restart" when CDP is already connected
const cdpPrimaryLabelKey = computed(() =>
  cdpStatus.value?.connected ? 'settings.cdp_restart' : 'settings.cdp_launch'
)
const cdpFetching = ref(false)
const cdpFetchSuccess = ref(false)
const cdpFetchError = ref('')
const cdpActionBusy = ref(false)
const cdpLaunchSuccess = ref('')
const cdpLaunchError = ref('')
const shortcutCreating = ref(false)
const shortcutSuccess = ref(false)
const shortcutError = ref('')
const cdpDialogOpen = ref(false)
const discordWasRunning = ref(false)
const discordWasConnected = ref(false)
const ownerConflict = ref(false)
const { debugInfo, loadDebugInfo: readDebugInfo, fetchCdpPreview } = useSuperPropertiesDiagnostics()
const debugInfoLoading = ref(false)
const devtoolsEnabled = ref(false)
const devtoolsBusy = ref(false)
const devtoolsMessage = ref('')
const oauthRelayRunning = ref(false)
const oauthRelayBusy = ref(false)
const cdpRecoverBusy = ref(false)
const cdpRecoverMessage = ref('')

async function loadPowerToolsStatus() {
  try {
    const [dt, relay] = await Promise.all([
      getDiscordDevtoolsStatus(),
      getOAuthRelayStatus(),
    ])
    devtoolsEnabled.value = dt.enabled
    oauthRelayRunning.value = relay.running
  } catch {
    // Ignore in browser/non-Tauri preview
  }
}

async function handleEnableDevtools() {
  devtoolsBusy.value = true
  devtoolsMessage.value = ''
  try {
    const res = await enableDiscordDevtools()
    devtoolsEnabled.value = res.enabled
    devtoolsMessage.value = res.updatedFiles.length > 0
      ? `Enabled in ${res.updatedFiles.length} Discord settings file(s). Restart Discord to apply.`
      : 'DevTools already enabled in Discord settings.json.'
  } catch (e) {
    devtoolsMessage.value = commandErrorMessage(e)
  } finally {
    devtoolsBusy.value = false
  }
}

async function handleToggleOAuthRelay() {
  oauthRelayBusy.value = true
  try {
    const res = oauthRelayRunning.value ? await stopOAuthRelay() : await startOAuthRelay()
    oauthRelayRunning.value = res.running
  } finally {
    oauthRelayBusy.value = false
  }
}

async function handleRestartAndReattachCdp() {
  cdpRecoverBusy.value = true
  cdpRecoverMessage.value = 'Restarting Discord with CDP...'
  try {
    await restartDiscordCdp(questsStore.cdpPort)
    for (let i = 0; i < 12; i++) {
      await new Promise(resolve => setTimeout(resolve, 1000))
      const ok = await checkCdpStatus(questsStore.cdpPort)
      if (ok) {
        questsStore.cdpAvailable = true
        await clients.refresh(questsStore.cdpPort)
        cdpRecoverMessage.value = `Re-attached to CDP port ${questsStore.cdpPort}.`
        return
      }
    }
    cdpRecoverMessage.value = 'Discord restarted; waiting for CDP port timed out. Click Check CDP again.'
  } catch (e) {
    cdpRecoverMessage.value = commandErrorMessage(e)
  } finally {
    cdpRecoverBusy.value = false
  }
}

onMounted(() => {
  void loadPowerToolsStatus()
})

const cdpSectionTone = computed<SettingsTone>(() => cdpStatus.value?.connected ? 'success' : 'warning')
const cdpStatusTone = computed<SettingsTone>(() => {
  if (cdpChecking.value) return 'info'
  return cdpStatus.value?.connected ? 'success' : 'warning'
})
const cdpStatusIcon = computed(() => {
  if (cdpChecking.value) return Loader2
  return cdpStatus.value?.connected ? Wifi : WifiOff
})
const debugInfoSourceTone = computed<SettingsTone>(() => {
  const source = debugInfo.value?.source ?? ''
  if (source.includes('CDP')) return 'success'
  if (source.includes('Remote')) return 'warning'
  return 'danger'
})

async function checkCdp() {
  cdpChecking.value = true
  try {
    const snapshot = await clients.refresh(questsStore.cdpPort)
    questsStore.cdpAvailable = snapshot?.endpoint.status === 'discordReady'
  } finally {
    cdpChecking.value = false
  }
}

async function loadDebugInfo() {
  debugInfoLoading.value = true
  try {
    await readDebugInfo()
  } catch (e) {
    console.error('Failed to load debug info:', e)
  } finally {
    debugInfoLoading.value = false
  }
}

async function fetchCdpSuperProperties() {
  cdpFetching.value = true
  cdpFetchSuccess.value = false
  cdpFetchError.value = ''
  try {
    await fetchCdpPreview(questsStore.cdpPort)
    cdpFetchSuccess.value = true
    setTimeout(() => { cdpFetchSuccess.value = false }, 5000)
    await checkCdp()
  } catch (e) {
    cdpFetchError.value = commandErrorMessage(e)
    setTimeout(() => { cdpFetchError.value = '' }, 5000)
  } finally {
    cdpFetching.value = false
  }
}

async function createShortcut() {
  shortcutCreating.value = true
  shortcutSuccess.value = false
  shortcutError.value = ''
  try {
    const provider = clients.selectedProviderId.value
    const client = provider ? desktopClientArgForProvider(provider) : 'auto'
    await createDiscordCdpLauncherShortcut(
      questsStore.cdpPort,
      'auto',
      client,
      clients.installationPath(clients.selectedInstallation.value),
    )
    shortcutSuccess.value = true
    setTimeout(() => { shortcutSuccess.value = false }, 3000)
  } catch (e) {
    shortcutError.value = commandErrorMessage(e)
    setTimeout(() => { shortcutError.value = '' }, 5000)
  } finally {
    shortcutCreating.value = false
  }
}

function resetLaunchMessage() {
  cdpLaunchSuccess.value = ''
  cdpLaunchError.value = ''
}

async function requestCdpAction() {
  resetLaunchMessage()
  cdpActionBusy.value = true
  try {
    const snapshot = await clients.refresh(questsStore.cdpPort)
    if (!snapshot) throw new Error(clients.error.value ?? 'Desktop client state is unavailable')
    const running = clients.selectedIsRunning.value
    discordWasRunning.value = running
    discordWasConnected.value = snapshot.endpoint.status === 'discordReady'
    const selectedProvider = clients.selectedProviderId.value
    ownerConflict.value = snapshot.endpoint.status === 'discordReady'
      && selectedProvider !== null
      && snapshot.endpoint.ownerProviderId !== selectedProvider
    if (running || snapshot.endpoint.status === 'discordReady') {
      cdpDialogOpen.value = true
      return
    }
    await performLaunch(false)
  } catch (e) {
    cdpLaunchError.value = recordCdpLaunchError(e).message
    setTimeout(() => { cdpLaunchError.value = '' }, 6000)
  } finally {
    cdpActionBusy.value = false
  }
}

async function confirmCdpAction() {
  if (cdpActionBusy.value) return
  cdpDialogOpen.value = false
  await performLaunch(true)
}

async function useCurrentCdpOwner() {
  if (cdpActionBusy.value) return
  cdpActionBusy.value = true
  resetLaunchMessage()
  try {
    const snapshot = await clients.refresh(questsStore.cdpPort)
    const providerId = snapshot?.endpoint.ownerProviderId
    if (!snapshot || !providerId) return
    const ownerSession = findCurrentCdpOwnerSession(
      await listRunningDesktopCdpSessions(),
      questsStore.cdpPort,
      providerId,
    )
    if (!ownerSession) throw new Error('The current CDP owner could not be mapped to one exact installation.')
    const selection = selectionForCurrentCdpOwner(snapshot, ownerSession)
    const next = await clients.select(selection, questsStore.cdpPort)
    questsStore.desktopClient = desktopClientArgForProvider(providerId)
    ownerConflict.value = false
    cdpDialogOpen.value = false
    if (next.endpoint.status === 'discordReady') {
      questsStore.cdpAvailable = true
    }
  } catch (e) {
    cdpLaunchError.value = recordCdpLaunchError(e).message
    setTimeout(() => { cdpLaunchError.value = '' }, 8000)
  } finally {
    cdpActionBusy.value = false
  }
}

async function performLaunch(restart: boolean) {
  cdpActionBusy.value = true
  resetLaunchMessage()
  clearCdpLaunchError()

  if (!Number.isInteger(questsStore.cdpPort) || questsStore.cdpPort < 1024 || questsStore.cdpPort > 65535) {
    cdpLaunchError.value = recordCdpLaunchError(invalidCdpPortError(questsStore.cdpPort)).message
    cdpActionBusy.value = false
    return
  }

  try {
    const snapshot = await clients.refresh(questsStore.cdpPort)
    if (!snapshot) throw new Error(clients.error.value ?? 'Desktop client state is unavailable')
    const result = await launchDesktopClientCdp(
      questsStore.cdpPort,
      snapshot.selection,
      restart,
    )
    cdpLaunchSuccess.value = result.cdp_connected
      ? t('settings.cdp_launch_success')
      : t('settings.cdp_launch_started')
    setTimeout(() => { cdpLaunchSuccess.value = '' }, 5000)
    await checkCdp()
  } catch (e) {
    cdpLaunchError.value = recordCdpLaunchError(e).message
    setTimeout(() => { cdpLaunchError.value = '' }, 8000)
  } finally {
    cdpActionBusy.value = false
  }
}

onMounted(() => {
  checkCdp()
  loadDebugInfo()
  void clients.migrateLegacySelection(questsStore.cdpPort, questsStore.desktopClient)
})

watch(() => questsStore.cdpPort, () => {
  void checkCdp()
})
</script>

<template>
  <AlertDialog :open="cdpDialogOpen" @update:open="cdpDialogOpen = $event">
    <AlertDialogContent class="max-w-[520px]">
      <AlertDialogHeader>
        <AlertDialogTitle>
          {{ ownerConflict ? t('desktop_clients.owner_conflict_title') : discordWasConnected ? t('settings.cdp_dialog_title_connected') : t('settings.cdp_dialog_title_disconnected') }}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {{ ownerConflict ? t('desktop_clients.owner_conflict_desc') : discordWasConnected ? t('settings.cdp_dialog_desc_connected') : t('settings.cdp_dialog_desc_disconnected') }}
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>{{ t('dialog.cancel') }}</AlertDialogCancel>
        <Button v-if="ownerConflict" variant="outline" :disabled="cdpActionBusy" @click="useCurrentCdpOwner">
          {{ t('desktop_clients.use_current') }}
        </Button>
        <AlertDialogAction :disabled="cdpActionBusy" @click="confirmCdpAction">
          {{ ownerConflict ? t('desktop_clients.switch_selected') : t('settings.cdp_dialog_confirm') }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>

  <SettingsSectionCard
    :title="t('settings.cdp_title')"
    :description="t('settings.cdp_desc')"
    :icon="cdpStatus?.connected ? Wifi : WifiOff"
    :tone="cdpSectionTone"
    content-class="space-y-5"
  >
      <SettingsStatusPanel :tone="cdpStatusTone" :icon="cdpStatusIcon">
        <span>
          <template v-if="cdpChecking">{{ t('settings.cdp_checking') }}</template>
          <template v-else-if="cdpStatus?.connected">
            {{ t('settings.cdp_connected') }}
            <span v-if="cdpStatus.target_title" class="ml-1 text-muted-foreground">({{ cdpStatus.target_title }})</span>
          </template>
          <template v-else>{{ t('settings.cdp_disconnected') }}</template>
        </span>
        <template #actions>
          <Button
            variant="ghost"
            size="sm"
            class="h-8 gap-2 text-muted-foreground hover:text-foreground"
            @click="checkCdp"
            :disabled="cdpChecking"
          >
            <Loader2 v-if="cdpChecking" class="h-4 w-4 animate-spin" />
            <template v-else>{{ t('general.refresh') }}</template>
          </Button>
        </template>
      </SettingsStatusPanel>

      <div class="ui-recess space-y-3 rounded-xl border border-border/60 p-4" data-settings-search :data-search-label="t('settings.integration_setup')">
        <p class="text-sm font-semibold">{{ t('settings.integration_setup') }}</p>
        <DesktopClientPicker @changed="checkCdp" />
        <p class="text-sm text-muted-foreground">{{ t('settings.cdp_launch_desc') }}</p>
        <div class="flex flex-wrap items-center gap-2">
          <Button
            :variant="cdpStatus?.connected ? 'outline' : 'default'"
            :class="cn('gap-2', cdpStatus?.connected ? settingToneClass.warning.buttonSoft : 'shadow-sm')"
            @click="requestCdpAction"
            :disabled="cdpActionBusy"
          >
            <Loader2 v-if="cdpActionBusy" class="h-4 w-4 animate-spin" />
            <Play v-else class="h-4 w-4" />
            {{ t(cdpPrimaryLabelKey) }}
          </Button>
        </div>
        <SettingsStatusPanel v-if="cdpLaunchSuccess" tone="success" :icon="Check">
          {{ cdpLaunchSuccess }}
        </SettingsStatusPanel>
        <SettingsStatusPanel v-if="cdpLaunchError" tone="danger">
          {{ cdpLaunchError }}
        </SettingsStatusPanel>
      </div>

      <div class="ui-recess space-y-3 rounded-xl border border-border/60 p-4" data-settings-search :data-search-label="t('settings.cdp_shortcut_title')">
        <p class="text-sm font-semibold">{{ t('settings.cdp_shortcut_title') }}</p>
        <p class="text-sm text-muted-foreground">{{ t('settings.cdp_shortcut_desc') }}</p>
        <div class="flex flex-wrap items-center gap-2">
          <Button
            variant="outline"
            :class="cn('gap-2', settingToneClass.info.buttonSoft)"
            @click="createShortcut"
            :disabled="shortcutCreating"
          >
            <Loader2 v-if="shortcutCreating" class="h-4 w-4 animate-spin" />
            {{ t('settings.cdp_create_shortcut') }}
          </Button>
        </div>
        <SettingsStatusPanel v-if="shortcutSuccess" tone="success" :icon="Check">
          {{ t('settings.cdp_shortcut_success') }}
        </SettingsStatusPanel>
        <SettingsStatusPanel v-if="shortcutError" tone="danger">
          {{ shortcutError }}
        </SettingsStatusPanel>
      </div>

      <AdvancedDisclosure
        :title="t('settings.client_emulation')"
        :description="t('settings.client_emulation_desc')"
        tone="info"
        default-open
      >
        <div class="space-y-3">
          <div v-if="cdpStatus?.connected" class="flex flex-wrap items-center gap-3">
            <Button
              variant="outline"
              size="sm"
              :class="cn('gap-2', settingToneClass.primary.buttonSoft)"
              @click="fetchCdpSuperProperties"
              :disabled="cdpFetching"
            >
              <Loader2 v-if="cdpFetching" class="h-4 w-4 animate-spin" />
              <Link2 v-else class="h-4 w-4" />
              {{ t('settings.cdp_sync') }}
            </Button>
            <Badge
              v-if="cdpFetchSuccess"
              variant="outline"
              :class="cn('gap-1', settingToneClass.success.badge)"
            >
              <Check class="h-3 w-3" /> {{ t('settings.cdp_sync_success') }}
            </Badge>
            <Badge
              v-if="cdpFetchError"
              variant="outline"
              :class="settingToneClass.danger.badge"
            >
              {{ cdpFetchError }}
            </Badge>
          </div>
          <template v-if="debugInfo">
            <div class="flex flex-wrap items-center gap-2">
              <Badge
                variant="outline"
                :class="settingToneClass[debugInfoSourceTone].badge"
              >
                {{ debugInfo.source }}
              </Badge>
              <span class="text-xs text-muted-foreground">{{ t('settings.super_props_mode') }}</span>
            </div>
            <div class="grid gap-2 md:grid-cols-2">
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_client_build_number') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.client_build_number }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_client_version') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.client_version ?? '—' }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_native_build_number') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.native_build_number ?? '—' }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_os') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.os }} {{ debugInfo.super_properties?.os_version }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_client_type') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.browser }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_electron_version') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.browser_version ?? '—' }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_release_channel') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.release_channel }}</p>
              </div>
              <div class="rounded-md border bg-muted/30 px-3 py-2">
                <p class="text-[11px] text-muted-foreground">{{ t('settings.field_system_locale') }}</p>
                <p class="mt-1 truncate font-mono text-sm font-medium">{{ debugInfo.super_properties?.system_locale }}</p>
              </div>
            </div>
          </template>
        </div>
      </AdvancedDisclosure>

      <div class="mt-4 space-y-3 rounded-xl border border-border/60 bg-muted/20 p-4">
        <div class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Power Tools & Recovery</div>
        <div class="flex flex-wrap items-center gap-2">
          <Button variant="outline" size="sm" :disabled="cdpRecoverBusy" @click="handleRestartAndReattachCdp">
            <Loader2 v-if="cdpRecoverBusy" class="mr-1.5 h-3.5 w-3.5 animate-spin" />
            Restart Discord & Re-attach CDP
          </Button>
          <Button variant="outline" size="sm" :disabled="devtoolsBusy" @click="handleEnableDevtools">
            <Loader2 v-if="devtoolsBusy" class="mr-1.5 h-3.5 w-3.5 animate-spin" />
            <Check v-else-if="devtoolsEnabled" class="mr-1.5 h-3.5 w-3.5 text-emerald-500" />
            {{ devtoolsEnabled ? 'DevTools Enabled' : 'Enable Discord DevTools' }}
          </Button>
          <Button
            :variant="oauthRelayRunning ? 'default' : 'outline'"
            size="sm"
            :disabled="oauthRelayBusy"
            @click="handleToggleOAuthRelay"
          >
            <Loader2 v-if="oauthRelayBusy" class="mr-1.5 h-3.5 w-3.5 animate-spin" />
            OAuth Relay (127.0.0.1:43210): {{ oauthRelayRunning ? 'ON' : 'OFF' }}
          </Button>
        </div>
        <p v-if="cdpRecoverMessage" class="text-xs text-muted-foreground">{{ cdpRecoverMessage }}</p>
        <p v-if="devtoolsMessage" class="text-xs text-muted-foreground">{{ devtoolsMessage }}</p>
      </div>

  </SettingsSectionCard>
</template>
