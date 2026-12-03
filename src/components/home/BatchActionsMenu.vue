<script setup lang="ts">
import { computed } from 'vue'
import { Check, Gamepad2, Gift, ListChecks, MonitorPlay } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { Button } from '@/components/ui/button'

const { t } = useI18n()

const props = defineProps<{
  acceptCount: number
  completeAllCount: number
  videoCount: number
  gameCount: number
  claimCount?: number
  disabled?: boolean
}>()

const emit = defineEmits<{
  acceptAll: []
  completeAll: []
  completeVideo: []
  completeGame: []
  claimAll: []
}>()

const hasActions = computed(() =>
  props.acceptCount > 0 ||
  props.completeAllCount > 0 ||
  props.videoCount > 0 ||
  props.gameCount > 0 ||
  (props.claimCount ?? 0) > 0
)
</script>

<template>
  <div
    v-if="hasActions"
    class="mt-3 border-t border-border/60 pt-3"
    :aria-label="t('home.batch_actions')"
  >
    <div class="flex max-w-full flex-wrap items-center gap-2">
      <Button
        v-if="acceptCount > 0"
        size="sm"
        variant="secondary"
        class="min-w-0 max-w-full gap-2"
        :disabled="disabled"
        @click="emit('acceptAll')"
      >
        <Check class="h-4 w-4" />
        <span class="min-w-0 truncate">{{ t('home.accept_all') }}</span>
        <span class="shrink-0 tabular-nums opacity-70">{{ acceptCount }}</span>
      </Button>
      <Button
        v-if="completeAllCount > 0"
        size="sm"
        class="min-w-0 max-w-full gap-2"
        :disabled="disabled"
        @click="emit('completeAll')"
      >
        <ListChecks class="h-4 w-4" />
        <span class="min-w-0 truncate">{{ t('home.complete_all_tasks') }}</span>
        <span class="shrink-0 tabular-nums opacity-80">{{ completeAllCount }}</span>
      </Button>
      <Button
        v-if="videoCount > 0"
        size="sm"
        variant="outline"
        class="min-w-0 max-w-full gap-2"
        :disabled="disabled"
        @click="emit('completeVideo')"
      >
        <MonitorPlay class="h-4 w-4" />
        <span class="min-w-0 truncate">{{ t('home.complete_all_video') }}</span>
        <span class="shrink-0 tabular-nums opacity-70">{{ videoCount }}</span>
      </Button>
      <Button
        v-if="gameCount > 0"
        size="sm"
        variant="outline"
        class="min-w-0 max-w-full gap-2"
        :disabled="disabled"
        @click="emit('completeGame')"
      >
        <Gamepad2 class="h-4 w-4" />
        <span class="min-w-0 truncate">{{ t('home.complete_all_game') }}</span>
        <span class="shrink-0 tabular-nums opacity-70">{{ gameCount }}</span>
      </Button>
      <Button
        v-if="(claimCount ?? 0) > 0"
        size="sm"
        class="min-w-0 max-w-full gap-2 bg-green-600 text-white hover:bg-green-700"
        :disabled="disabled"
        @click="emit('claimAll')"
      >
        <Gift class="h-4 w-4" />
        <span class="min-w-0 truncate">Claim All</span>
        <span class="shrink-0 tabular-nums opacity-80">{{ claimCount }}</span>
      </Button>
    </div>
  </div>
</template>
