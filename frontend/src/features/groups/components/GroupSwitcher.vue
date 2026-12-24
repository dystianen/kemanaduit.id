<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Check, ChevronDown, User, Users } from 'lucide-vue-next'
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const open = ref(false)
const busy = ref(false)
const root = ref<HTMLElement | null>(null)
const trigger = ref<HTMLButtonElement | null>(null)
const menu = ref<HTMLElement | null>(null)
const menuId = useId()

const groups = computed(() => session.me?.groups ?? [])
const active = computed(() => session.activeGroup)

function items(): HTMLElement[] {
  return menu.value
    ? Array.from(menu.value.querySelectorAll<HTMLElement>('[role="menuitemradio"]'))
    : []
}

function close(returnFocus = false) {
  open.value = false
  if (returnFocus) trigger.value?.focus()
}

async function toggle() {
  open.value = !open.value
  if (open.value) {
    await nextTick()
    const list = items()
    ;(list.find((el) => el.getAttribute('aria-checked') === 'true') ?? list[0])?.focus()
  }
}

function onMenuKey(e: KeyboardEvent) {
  const list = items()
  const i = list.indexOf(document.activeElement as HTMLElement)
  if (e.key === 'ArrowDown') list[(i + 1) % list.length]?.focus()
  else if (e.key === 'ArrowUp') list[(i - 1 + list.length) % list.length]?.focus()
  else if (e.key === 'Home') list[0]?.focus()
  else if (e.key === 'End') list[list.length - 1]?.focus()
  else if (e.key === 'Escape' || e.key === 'Tab') {
    if (e.key === 'Escape') e.stopPropagation()
    close(e.key === 'Escape')
    return
  } else return
  e.preventDefault()
}

function onDocClick(e: MouseEvent) {
  if (root.value && !root.value.contains(e.target as Node)) close()
}

watch(open, (v) => {
  if (v) document.addEventListener('mousedown', onDocClick)
  else document.removeEventListener('mousedown', onDocClick)
})
onBeforeUnmount(() => document.removeEventListener('mousedown', onDocClick))

async function select(id: number) {
  close(true)
  if (id === active.value?.id || busy.value) return
  busy.value = true
  try {
    await session.switchGroup(id)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('groups.switchFailed'))
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div ref="root" class="relative min-w-0">
    <button
      ref="trigger"
      type="button"
      :class="[
        'flex h-11 max-w-full min-w-0 items-center gap-2 rounded-full pr-3 pl-1.5 text-sm font-semibold transition-[background-color,border-color,color,scale] active:scale-[0.97]',
        open
          ? 'border border-fg bg-fg text-on-accent'
          : 'glass text-fg hover:border-fg/20 hover:bg-glass-strong',
      ]"
      aria-haspopup="menu"
      :aria-expanded="open"
      :aria-controls="menuId"
      :aria-busy="busy || undefined"
      @click="toggle"
    >
      <span
        :class="[
          'grid size-8 shrink-0 place-items-center rounded-full transition-colors',
          open ? 'bg-on-accent text-fg' : 'bg-fg text-on-accent',
        ]"
        aria-hidden="true"
      >
        <component :is="active?.is_personal ? User : Users" :size="16" :stroke-width="1.75" />
      </span>
      <span class="sr-only">{{ t('groups.activeSr') }}</span>
      <span class="truncate">{{ active?.name ?? t('groups.pick') }}</span>
      <ChevronDown
        :class="[
          'shrink-0 transition-[rotate] duration-(--duration-base) ease-out',
          open ? 'rotate-180 text-on-accent/60' : 'text-fg-subtle',
        ]"
        :size="16"
        :stroke-width="1.75"
        aria-hidden="true"
      />
    </button>

    <Transition
      enter-active-class="transition-[opacity,scale,translate] duration-(--duration-base) ease-out"
      leave-active-class="transition-[opacity,scale] duration-(--duration-fast) ease-out"
      enter-from-class="-translate-y-1 scale-[0.98] opacity-0"
      leave-to-class="scale-[0.98] opacity-0"
    >
      <div
        v-if="open"
        :id="menuId"
        ref="menu"
        role="menu"
        :aria-label="t('groups.pick')"
        class="surface-raised absolute top-full left-0 z-40 mt-2 w-[min(18rem,calc(100vw-2rem))] origin-top-left rounded-inner bg-bg/80 p-1.5 md:right-0 md:left-auto md:origin-top-right"
        @keydown="onMenuKey"
      >
        <button
          v-for="g in groups"
          :key="g.id"
          type="button"
          role="menuitemradio"
          :aria-checked="g.id === active?.id"
          tabindex="-1"
          :class="[
            'flex min-h-12 w-full items-center gap-3 rounded-control px-3 text-left transition-colors',
            g.id === active?.id
              ? 'bg-fg text-on-accent'
              : 'text-fg hover:bg-glass-strong focus-visible:bg-glass-strong',
          ]"
          @click="select(g.id)"
        >
          <component
            :is="g.is_personal ? User : Users"
            :class="['shrink-0', g.id === active?.id ? 'text-on-accent' : 'text-fg-muted']"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span class="min-w-0 flex-1">
            <span class="block truncate text-sm font-semibold">{{ g.name }}</span>
            <span
              :class="[
                'block text-xs',
                g.id === active?.id ? 'text-on-accent/70' : 'text-fg-subtle',
              ]"
            >
              {{
                g.is_personal
                  ? t('groups.personal')
                  : `${t('groups.memberCount', g.member_count)} · ${t(g.role === 'owner' ? 'groups.owner' : 'groups.member')}`
              }}
            </span>
          </span>
          <Check
            v-if="g.id === active?.id"
            class="shrink-0 text-on-accent"
            :size="18"
            :stroke-width="2"
            aria-hidden="true"
          />
        </button>
      </div>
    </Transition>
  </div>
</template>
