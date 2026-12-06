<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { networkMediaUrl } from '@/utils/networkMedia'
import { ref, computed, watch } from 'vue'
import { useAuthStore } from '@/stores/auth'
import { useUserBadgesStore } from '@/stores/userBadges'
import { ACCOUNT_BADGES, badgeCount, badgeIcon } from '@/utils/userBadges'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { DropdownMenuItem } from '@/components/ui/dropdown-menu'
import { Check, ChevronDown, Gamepad2, LogOut, Plus, Swords, Trash2, Trophy } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import IconMenu from './IconMenu.vue'
import { Input } from '@/components/ui/input'
import { Button } from '@/components/ui/button'

withDefaults(defineProps<{ compact?: boolean; suspended?: boolean }>(), { compact: false, suspended: false })
const { t, locale } = useI18n()
const authStore = useAuthStore()
const badgesStore = useUserBadgesStore()
const emit = defineEmits<{ logout: []; farm: [] }>()
const user = computed(() => authStore.user)
const label = computed(() => t('sidebar.account_menu', { name: user.value?.global_name || user.value?.username }))
const open = ref(false)
const failedIcons = ref(new Set<number>())
const addingToken = ref(false)
const newTokenInput = ref('')
const addAccountBusy = ref(false)
const badgeRows = computed(() => ACCOUNT_BADGES.flatMap(definition => {
  const badge = badgesStore.badges.find(b => b.badge_id === definition.id && b.owned === true)
  if (!badge) return []
  const count = badgeCount(badge, definition.unit)
  return [{
    ...definition,
    icon: badgeIcon(badge, isTauri()),
    fallbackIcon: { games: Gamepad2, quests: Trophy, hours: Swords }[definition.kind],
    text: count === null && typeof badge?.info_label === 'string' && badge.info_label
      ? badge.info_label
      : t(`sidebar.badges_${definition.kind}`, { count: count?.toLocaleString(locale.value) ?? '—' }),
  }]
}))
watch(() => badgesStore.badges, () => { failedIcons.value = new Set() })
watch(open, visible => { if (visible) void badgesStore.refresh() })
const avatarUrl = computed(() => user.value?.avatar
  ? networkMediaUrl(`https://cdn.discordapp.com/avatars/${user.value.id}/${user.value.avatar}.png?size=128`) : undefined)
function handleLogout() { open.value = false; emit('logout') }
function handleFarm() { open.value = false; emit('farm') }
async function handleSwitchAccount(accountId: string) {
  if (accountId === user.value?.id) return
  open.value = false
  await authStore.switchAccount(accountId)
}
function handleRemoveAccount(accountId: string, event: Event) {
  event.stopPropagation()
  authStore.removeSavedAccount(accountId)
}
async function handleAddTokenAccount() {
  const tokenVal = newTokenInput.value.trim()
  if (!tokenVal || addAccountBusy.value) return
  addAccountBusy.value = true
  try {
    const ok = await authStore.loginWithToken(tokenVal)
    if (ok) {
      newTokenInput.value = ''
      addingToken.value = false
      open.value = false
    }
  } finally {
    addAccountBusy.value = false
  }
}
</script>

<template>
  <IconMenu v-if="user" v-model:open="open" :label="label" side="bottom" :suspended="suspended" content-class="w-64">
    <template #trigger>
        <button type="button" :aria-label="label" :class="compact ? 'app-rail-button' : 'inline-flex w-full items-center justify-between gap-2 rounded-xl border border-border/50 bg-background/45 px-2.5 py-2 transition-colors hover:border-primary/35 hover:bg-muted/60 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring'">
          <span class="flex min-w-0 items-center gap-2.5">
            <Avatar class="h-8 w-8 shrink-0 ring-1 ring-border/60">
              <AvatarImage v-if="avatarUrl" :src="avatarUrl" :alt="user.username" />
              <AvatarFallback>{{ user.username[0]?.toUpperCase() }}</AvatarFallback>
            </Avatar>
            <span v-if="!compact" class="hidden min-w-0 flex-col items-start leading-tight md:inline-flex">
              <span class="max-w-[110px] truncate text-xs font-semibold text-foreground">{{ user.global_name || user.username }}</span>
              <span class="max-w-[110px] truncate text-[11px] text-muted-foreground">@{{ user.username }}</span>
            </span>
          </span>
          <ChevronDown v-if="!compact" class="hidden h-4 w-4 shrink-0 text-muted-foreground transition-transform md:block" :class="open && 'rotate-180'" />
        </button>
    </template>
      <div class="flex items-center gap-3 px-2 py-3">
        <Avatar class="h-10 w-10 shrink-0">
          <AvatarImage v-if="avatarUrl" :src="avatarUrl" :alt="user.username" />
          <AvatarFallback>{{ user.username[0]?.toUpperCase() }}</AvatarFallback>
        </Avatar>
        <div class="min-w-0">
          <p class="truncate text-sm font-medium">{{ user.global_name || user.username }}</p>
          <p class="truncate text-xs text-muted-foreground">@{{ user.username }}</p>
        </div>
      </div>
      <ul v-if="badgeRows.length" class="account-badges mx-2 mb-2 space-y-2 border-t border-border pt-3 pb-1" :aria-label="t('sidebar.badges')" :aria-busy="badgesStore.loading">
        <li v-for="badge in badgeRows" :key="badge.id" class="flex items-center gap-3 text-xs leading-5">
          <img v-if="badge.icon && !failedIcons.has(badge.id)" :src="networkMediaUrl(badge.icon)" alt="" aria-hidden="true" class="h-5 w-5 shrink-0 object-contain" @error="failedIcons.add(badge.id)" />
          <component :is="badge.fallbackIcon" v-else class="h-5 w-5 shrink-0 text-muted-foreground" :stroke-width="1.5" aria-hidden="true" />
          <span class="min-w-0 flex-1 tabular-nums" :class="!badgesStore.badges.length && 'text-muted-foreground'">{{ badge.text }}</span>
          <DropdownMenuItem v-if="badge.kind !== 'quests'" as="button" type="button" class="shrink-0 cursor-pointer px-1.5 py-0.5 text-xs text-primary focus:bg-primary/10 focus:text-primary" @select="handleFarm">
            {{ t('sidebar.badges_farm') }}
          </DropdownMenuItem>
        </li>
      </ul>
      <p v-if="badgesStore.failed && !badgesStore.badges.length" class="px-2 pb-2 text-xs text-muted-foreground" role="status">{{ t('sidebar.badges_unavailable') }}</p>
      <div v-if="authStore.savedAccounts.length > 0" class="mx-2 mb-1 border-t border-border pt-2">
        <div class="px-2 pb-1 text-[10px] font-semibold uppercase tracking-wider text-muted-foreground">Saved Accounts</div>
        <div class="max-h-40 space-y-0.5 overflow-y-auto">
          <div
            v-for="acc in authStore.savedAccounts"
            :key="acc.id"
            class="flex items-center justify-between gap-1 rounded-md px-2 py-1.5 text-xs hover:bg-muted/70"
          >
            <button
              type="button"
              class="flex min-w-0 flex-1 items-center gap-2 text-left"
              @click="handleSwitchAccount(acc.id)"
            >
              <Check v-if="acc.id === user.id" class="h-3.5 w-3.5 shrink-0 text-primary" />
              <span v-else class="h-3.5 w-3.5 shrink-0" />
              <span class="truncate font-medium">{{ acc.global_name || acc.username }}</span>
            </button>
            <button
              v-if="acc.id !== user.id"
              type="button"
              class="rounded p-1 text-muted-foreground hover:bg-destructive/15 hover:text-destructive"
              aria-label="Remove saved account"
              @click="handleRemoveAccount(acc.id, $event)"
            >
              <Trash2 class="h-3 w-3" />
            </button>
          </div>
        </div>
      </div>
      <div class="mx-2 mb-1 h-px bg-border" />
      <div v-if="addingToken" class="space-y-2 px-2 py-2" @keydown.stop>
        <Input
          v-model="newTokenInput"
          type="password"
          placeholder="Paste Discord token..."
          class="h-8 text-xs"
          :disabled="addAccountBusy"
          @keydown.enter.prevent="handleAddTokenAccount"
        />
        <div class="flex gap-1.5">
          <Button size="sm" class="h-7 flex-1 text-xs" :disabled="addAccountBusy || !newTokenInput.trim()" @click="handleAddTokenAccount">
            {{ addAccountBusy ? 'Adding...' : 'Add & Switch' }}
          </Button>
          <Button size="sm" variant="ghost" class="h-7 text-xs" :disabled="addAccountBusy" @click="addingToken = false">
            Cancel
          </Button>
        </div>
      </div>
      <button
        v-else
        type="button"
        class="flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-sm hover:bg-accent hover:text-accent-foreground"
        @click.stop="addingToken = true"
      >
        <Plus class="h-4 w-4" />Add Account by Token
      </button>
      <DropdownMenuItem class="gap-2 text-destructive focus:bg-destructive/10 focus:text-destructive" @select="handleLogout">
        <LogOut class="h-4 w-4" />{{ t('general.logout') }}
      </DropdownMenuItem>
  </IconMenu>
</template>
