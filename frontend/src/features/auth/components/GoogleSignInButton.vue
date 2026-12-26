<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { onMounted, ref } from 'vue'
import { loadGoogleIdentity } from '../lib/googleIdentity'

/** Google's own "Sign in with Google" button; emits the ID token it returns. */
const props = withDefaults(
  defineProps<{ clientId: string; text?: 'continue_with' | 'signin_with' | 'signup_with' }>(),
  { text: 'continue_with' },
)
const emit = defineEmits<{ credential: [token: string]; error: [] }>()

const { locale } = useI18n()
const container = ref<HTMLElement | null>(null)
const failed = ref(false)

onMounted(async () => {
  try {
    const gid = await loadGoogleIdentity()
    if (!container.value) return
    gid.initialize({
      client_id: props.clientId,
      callback: (r) => emit('credential', r.credential),
      ux_mode: 'popup',
      cancel_on_tap_outside: true,
    })
    gid.renderButton(container.value, {
      type: 'standard',
      theme: 'filled_black',
      size: 'large',
      shape: 'pill',
      text: props.text,
      logo_alignment: 'center',
      width: Math.min(Math.max(container.value.clientWidth, 200), 400),
      locale: locale.value,
    })
  } catch {
    failed.value = true
    emit('error')
  }
})
</script>

<template>
  <div class="flex min-h-11 w-full justify-center" data-test="google-signin">
    <!-- The page is color-scheme: dark but Google's iframe is light; a mismatch makes the
         browser paint the iframe's backdrop opaque white. Matching it keeps it transparent. -->
    <div
      v-show="!failed"
      ref="container"
      class="flex w-full justify-center"
      style="color-scheme: light"
    />
  </div>
</template>
