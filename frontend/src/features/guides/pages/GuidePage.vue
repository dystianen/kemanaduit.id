<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import AppBackground from '@/layouts/AppBackground.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import AppLogo from '@/shared/ui/AppLogo.vue'
import SiteFooter from '../components/SiteFooter.vue'
import { BOT_URL, findGuide, guides } from '../content'

const route = useRoute()
// The router only sends paths that have a guide here.
const guide = computed(() => findGuide(route.path) ?? guides[0]!)
const related = computed(() => guides.filter((g) => g.path !== guide.value.path))
</script>

<template>
  <AppBackground />
  <div class="guide min-h-dvh text-fg" lang="id">
    <header
      class="wrap flex items-center justify-between gap-4 pt-[max(1.25rem,env(safe-area-inset-top))]"
    >
      <RouterLink to="/" class="flex items-center gap-3 rounded-control" aria-label="kemanaduit.id">
        <AppLogo :size="40" />
        <span class="font-display text-lg">kemanaduit.id</span>
      </RouterLink>
      <AppButton variant="ghost" size="sm" to="/login">Masuk</AppButton>
    </header>

    <main class="wrap">
      <article class="article">
        <nav aria-label="Breadcrumb" class="text-sm text-fg-subtle">
          <ol class="flex flex-wrap gap-2">
            <li><RouterLink to="/" class="hover:text-fg">Kemanaduit</RouterLink></li>
            <li aria-hidden="true">›</li>
            <li aria-current="page" class="text-fg-muted">{{ guide.linkLabel }}</li>
          </ol>
        </nav>

        <h1 class="title mt-6 font-display">{{ guide.h1 }}</h1>
        <p class="mt-6 text-lg leading-relaxed text-fg-muted">{{ guide.lead }}</p>
        <div class="cta mt-8">
          <AppButton variant="accent" size="lg" :href="BOT_URL">Mulai di Telegram</AppButton>
          <AppButton variant="ghost" size="lg" to="/login">Masuk lewat web</AppButton>
        </div>

        <section v-for="s in guide.sections" :key="s.heading" class="mt-14">
          <h2 class="heading font-display">{{ s.heading }}</h2>
          <p v-for="(p, i) in s.paragraphs" :key="i" class="mt-4 leading-relaxed text-fg-muted">
            {{ p }}
          </p>
          <ul v-if="s.list" class="list mt-4 grid gap-2 text-fg-muted">
            <li v-for="item in s.list" :key="item" class="leading-relaxed">{{ item }}</li>
          </ul>
          <ul v-if="s.chat" class="mt-6">
            <li
              v-for="c in s.chat"
              :key="c.message"
              class="grid items-center gap-3 border-b border-glass-border py-4 sm:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] sm:gap-6"
            >
              <p
                class="w-fit rounded-[18px] rounded-br-md bg-accent px-4 py-2 text-[15px] font-medium text-on-accent"
              >
                {{ c.message }}
              </p>
              <p class="leading-relaxed text-fg">{{ c.result }}</p>
            </li>
          </ul>
        </section>

        <section v-if="guide.faq.length" class="mt-14" aria-labelledby="faq-title">
          <h2 id="faq-title" class="heading font-display">Pertanyaan yang sering ditanyakan</h2>
          <dl class="mt-4">
            <div v-for="f in guide.faq" :key="f.q" class="border-b border-glass-border py-5">
              <dt class="font-display text-lg">{{ f.q }}</dt>
              <dd class="mt-2 leading-relaxed text-fg-muted">{{ f.a }}</dd>
            </div>
          </dl>
        </section>

        <section class="glass mt-14 rounded-card p-7 sm:p-10">
          <h2 class="heading font-display">Coba catat pengeluaran pertamamu hari ini.</h2>
          <p class="mt-3 leading-relaxed text-fg-muted">
            Gratis. Masuk dengan akun Telegram atau Google, tanpa install aplikasi.
          </p>
          <div class="cta mt-6">
            <AppButton variant="accent" size="lg" :href="BOT_URL">Mulai di Telegram</AppButton>
            <AppButton variant="ghost" size="lg" to="/login">Masuk lewat web</AppButton>
          </div>
        </section>

        <nav class="mt-14" aria-labelledby="related-title">
          <h2 id="related-title" class="font-display text-lg">Baca juga</h2>
          <ul class="mt-3 grid gap-2">
            <li v-for="g in related" :key="g.path">
              <RouterLink :to="g.path" class="text-accent hover:underline">{{ g.h1 }}</RouterLink>
            </li>
          </ul>
        </nav>
      </article>
    </main>
    <SiteFooter class="wrap mt-20" />
  </div>
</template>

<style scoped>
.wrap {
  width: 100%;
  max-width: 72rem;
  margin-inline: auto;
  padding-inline: 1.25rem;
}
@media (min-width: 640px) {
  .wrap {
    padding-inline: 2rem;
  }
}
.guide {
  overflow-x: clip;
}
.article {
  max-width: 46rem;
  padding-top: 3.5rem;
}
.title {
  font-size: clamp(2.2rem, 5.2vw, 3.5rem);
  line-height: 1.05;
  letter-spacing: -0.03em;
  text-wrap: balance;
}
.heading {
  font-size: clamp(1.45rem, 2.6vw, 1.9rem);
  line-height: 1.15;
  letter-spacing: -0.02em;
  text-wrap: balance;
}
.list {
  list-style: disc;
  padding-left: 1.25rem;
}
.cta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
}
</style>
