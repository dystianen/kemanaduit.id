# Cash Tracker MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aplikasi pencatat keuangan multi-user yang bisa dipakai end-to-end: catat transaksi lewat bot Telegram dengan bahasa natural, lalu lihat dan kelola datanya di dashboard Vue, dengan dukungan grup bersama.

**Architecture:**
- Satu binary Rust (axum) menyajikan REST API `/api/*`, endpoint webhook Telegram `/telegram/webhook`, dan (di dev) loop polling Telegram.
- Logika bisnis ada di `domain/` dan dipakai bersama oleh `api/` dan `telegram/`.
- Parser pesan murni berbasis aturan (tanpa AI).
- Frontend Vue 3 SPA memanggil API lewat cookie session.
- Produksi: Caddy menyajikan SPA statis dan meneruskan `/api` + `/telegram` ke backend. Semua berjalan sebagai container **Podman** (`podman compose`) di VPS. Database: **PostgreSQL 16**.

**Tech Stack:**
- Backend: Rust (edition 2021), axum 0.8, tokio, sqlx 0.8 (postgres, macros, migrate, chrono), PostgreSQL 16, reqwest (rustls), serde, chrono + chrono-tz, hmac + sha2, async-trait, tower-http, axum-extra (cookie), tracing.
- Frontend: Vue 3 + Vite + TypeScript (strict), vue-router, pinia, @tanstack/vue-query, Tailwind CSS v4, Chart.js 4 + vue-chartjs (tree-shaken: hanya komponen yang dipakai yang di-register), lucide-vue-next, vitest + @vue/test-utils.

**Spec:** `PRD.md` (Bagian B, v1.1). Scope = baris **MVP (Fase 1)** di §10.

## Global Constraints

- Nominal uang selalu `i64` rupiah (`BIGINT` di DB). Tidak boleh ada float di penyimpanan maupun perhitungan saldo.
- Semua primary key `BIGSERIAL` / `i64`, karena `callback_data` Telegram maksimal **64 byte**.
- Zona waktu user default `Asia/Jakarta`. `occurred_on` bertipe `DATE` dan dihitung dari waktu sekarang di zona waktu user.
- `period_start_day` bernilai 1..=28, default 1.
- Kategori, kantong, dan transaksi dimiliki **grup** (`group_id`). Setiap user punya tepat satu grup Personal (`is_personal = true`) yang tidak bisa menerima undangan.
- Endpoint yang berada di bawah suatu grup mengembalikan **404** kalau user bukan anggota grup itu. Ini juga berlaku kalau resource (transaksi/kantong/kategori) milik grup lain.
- Owner dan member boleh mengedit/menghapus **semua** transaksi grup. Setiap edit mengisi `updated_by`.
- Error API berformat JSON `{"error": "<code>", "message": "<teks Indonesia>"}` dengan code `not_found` (404), `forbidden` (403), `unauthorized` (401), `validation` (422), `internal` (500).
- Session memakai cookie `ct_session` (HttpOnly, SameSite=Strict, Secure kecuali `COOKIE_SECURE=false`) dengan TTL 30 hari. Endpoint mutasi wajib `Content-Type: application/json` (selain itu 415).
- `short_id` transaksi berupa 5 karakter `[a-z0-9]`, unik per grup, ditampilkan sebagai `[#k3d9a]`.
- Pesan bot berupa **plain text** tanpa `parse_mode`.
- Format rupiah: `Rp18.000`, `Rp0`, `-Rp5.000`.
- Teks UI dan teks bot dalam Bahasa Indonesia.
- Tidak ada AI, WhatsApp, budget, recurring, ekspor, maupun PWA di plan ini (masuk Fase 2+).
- **Quality gate setiap task (wajib lulus sebelum commit):**
  - backend: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
  - frontend: `npm run lint && npm run typecheck && npm run test` (ESLint flat config `eslint-plugin-vue` + `typescript-eslint` + Prettier, `vue-tsc --noEmit`, `vitest run`)
- **Layering backend:**
  - `api/` = handler tipis (extract → panggil `domain/` → map ke JSON);
  - SQL hanya ada di `domain/`;
  - `telegram/` memanggil `domain/`, tidak pernah memanggil `api/`;
  - tidak ada `unwrap()`/`expect()` di jalur request (kecuali regex statis).
- **Struktur frontend berbasis fitur** (lihat Struktur File):
  - SFC `<script setup lang="ts">`, nama komponen PascalCase, composable `useXxx`, tanpa `any`;
  - data server hanya lewat vue-query di `features/*/api.ts`;
  - state global hanya sesi (pinia).
- **Desain:** semua UI memakai primitive di `shared/ui` dan token di bagian **Design System**. Tidak boleh ada hex warna mentah di komponen fitur.
- **Ringan:** semua halaman di-lazy-load lewat `() => import()` di router; chart hanya dimuat di halaman yang memakainya; font self-host woff2 (Sora 600, Plus Jakarta Sans 400/500/600, subset latin). Budget: entry chunk JS ≤ 120 KB gzip (dicek dari output `npm run build`).
- **Responsif:** layout dicek di lebar 360, 768, 1024, dan 1440 px. Tidak boleh ada scroll horizontal. Target sentuh minimal 44 px.

## Review Focus

1. **Koma pada nominal vs pemisah item.** `"kopi 18rb, parkir 5rb"` harus menjadi 2 transaksi, sedangkan `"jual lemari 1,5jt"` harus 1 transaksi Rp1.500.000. Dites di Task 3.
2. **Update Telegram terkirim ulang** (retry webhook dengan `update_id` yang sama) tidak boleh mencatat transaksi dua kali. Dites di Task 12.
3. **Batas hari di zona waktu.** Pesan jam 23:30 WIB (16:30 UTC) dicatat di tanggal hari itu, dan pesan jam 00:30 WIB (17:30 UTC hari sebelumnya) dicatat di tanggal baru. Dites di Task 4 dan Task 13.
4. **IDOR antar grup.** Mengubah/menghapus transaksi milik grup B lewat path grup A, atau memasang `category_id`/`wallet_id` milik grup lain, harus 404/422. Dites di Task 9.
5. **`callback_data` > 64 byte** membuat tombol ditolak Telegram. Semua callback hasil encode harus ≤ 64 byte, dites di Task 14.

---

## Struktur File

```
cash-tracker/
  PRD.md
  compose.yaml                    # prod: db (postgres:16), backend, web (caddy) — dijalankan dengan `podman compose`
  scripts/dev-db.sh               # dev/test: jalankan postgres:16 via `podman run` di port 5432
  Caddyfile
  .env.example
  scripts/set-webhook.sh
  backend/
    Cargo.toml
    Containerfile
    migrations/0001_init.sql
    src/
      main.rs                     # baca Config, pool, migrate, spawn polling (opsional), serve
      lib.rs                      # pub mod ...; pub fn build_app(state) -> Router
      config.rs                   # Config::from_env
      error.rs                    # AppError + IntoResponse
      state.rs                    # AppState
      util.rs                     # format_rupiah, random_token, short_id
      domain/
        mod.rs  types.rs          # TxKind, WalletKind, Role, Source
        period.rs                 # Period, range()
        seed.rs                   # DEFAULT_CATEGORIES, seed_group()
        users.rs  groups.rs  invites.rs  sessions.rs
        wallets.rs  categories.rs  transactions.rs  reports.rs
      parser/
        mod.rs  amount.rs  matcher.rs
      api/
        mod.rs                    # router /api
        extract.rs                # CurrentUser, JsonOnly
        auth.rs  me.rs  groups.rs  wallets.rs  categories.rs  transactions.rs  reports.rs
      telegram/
        mod.rs  types.rs  client.rs  webhook.rs  polling.rs
        login.rs                  # verifikasi Login Widget
        commands.rs  callbacks.rs  format.rs  keyboards.rs
        handler.rs                # handle_update: routing message/callback
        record.rs                 # alur pencatatan + prompt kategori
        queries.rs                # /saldo /hari /minggu /bulan /undo /hapus /edit /grup
    tests/
      common/mod.rs               # TestApp, login helper, request helper
      api_*.rs  bot_*.rs
  frontend/
    package.json  vite.config.ts  tsconfig.json  eslint.config.js  .prettierrc  index.html
    Containerfile                 # build statis, di-copy ke image caddy
    src/
      app/        main.ts  App.vue  router.ts
      styles/     main.css                      # Tailwind v4 + @theme token (Design System)
      shared/
        api/      client.ts  types.ts
        lib/      format.ts  period.ts
        ui/       GlassCard.vue  AppButton.vue  AppInput.vue  AppSelect.vue  Modal.vue
                  ConfirmDialog.vue  EmptyState.vue  StatCard.vue  Skeleton.vue  Toast.vue  useToast.ts
      layouts/    DashboardLayout.vue  SidebarRail.vue  BottomNav.vue  TopBar.vue  AppBackground.vue
      features/
        auth/          store.ts  api.ts  components/TelegramLoginButton.vue  pages/{LoginPage,MagicPage}.vue
        groups/        api.ts  components/GroupSwitcher.vue  pages/{GroupsPage,InvitePage}.vue
        transactions/  api.ts  components/{TxList,TxFormModal}.vue  pages/TransactionsPage.vue
        wallets/       api.ts  pages/WalletsPage.vue
        categories/    api.ts  pages/CategoriesPage.vue
        reports/       api.ts  components/{PeriodPicker,TrendChart,CategoryDonut}.vue  pages/{OverviewPage,SummaryPage}.vue
        settings/      pages/SettingsPage.vue
    tests/        shared/  features/        # struktur cermin src/
```

---

## Design System — "Warm Glass" (dark)

Arah visual mengikuti referensi: kartu kaca buram di atas latar gelap dengan cahaya hangat oranye/ungu, angka besar, sudut sangat bulat.

**Token** (didefinisikan sekali di `styles/main.css` lewat `@theme`, dipakai sebagai utility Tailwind):

| Token | Nilai |
|---|---|
| `--color-bg` | `#0E0D10` |
| `--color-glass` / `--color-glass-strong` | `rgb(255 255 255 / 0.06)` / `rgb(255 255 255 / 0.10)` |
| `--color-glass-border` | `rgb(255 255 255 / 0.10)` |
| `--color-fg` / `--color-fg-muted` / `--color-fg-subtle` | `#F5F4F2` / `rgb(245 244 242 / 0.66)` / `rgb(245 244 242 / 0.58)` |
| `--color-accent` (aksen utama, nav aktif, focus ring) | `#FF7A1A` |
| `--color-income` | `#C6F08A` |
| `--color-expense` | `#FF8A7A` |
| `--color-chart-1` / `--color-chart-2` | `#E8F25C` / `#F3EBC4` |
| `--radius-card` / `--radius-inner` / `--radius-control` | `28px` / `20px` / `14px` (tombol utama berbentuk pill) |
| Blur kaca | `backdrop-filter: blur(24px) saturate(140%)` + `box-shadow: 0 8px 32px rgb(0 0 0 / 0.35)` |
| Font | Display **Sora** (600) untuk judul & angka besar; body **Plus Jakarta Sans**; angka `tabular-nums` |
| Ikon | `lucide-vue-next`, 20 px, stroke 1.75 |

**Latar (`AppBackground.vue`):** `--color-bg` + 3 radial gradient fixed yang di-blur:
- oranye `#FF6B1A` opacity 0.35 di kanan atas;
- plum `#6B3B5E` 0.35 di kiri tengah;
- amber `#FFB36B` 0.15 di bawah.

**Fallback:** `@supports not (backdrop-filter: blur(1px))` → kaca diganti `rgb(32 30 34 / 0.94)`.

**Primitive `shared/ui`:**
- `GlassCard` (props `strong?`, `padding?: 'sm'|'md'|'lg'`)
- `AppButton` (variant `primary` = putih dengan teks gelap seperti "Start Now"; `accent` = oranye; `ghost` = kaca; `danger`; size `sm|md|lg`; state `loading`)
- `AppInput` / `AppSelect` (kaca, label + pesan error + hint)
- `Modal` (desktop: dialog tengah; < 768 px: bottom sheet; focus trap; Esc menutup)
- `ConfirmDialog`
- `EmptyState`
- `StatCard` (label, nilai besar Sora, delta opsional, garis aksen bawah berwarna seperti strip statistik di referensi)
- `Skeleton`
- `Toast` + `useToast()`

**Layout responsif:**
- **≥ 1024 px:**
  - `SidebarRail` berupa kaca melayang selebar 72 px berisi ikon + tooltip (Overview, Transaksi, Kantong, Kategori, Summary, Grup), dengan Pengaturan & Keluar di bawah; ikon aktif memakai latar `glass-strong` + titik aksen.
  - `TopBar`: judul halaman (Sora 32 px) di kiri; `GroupSwitcher`, tombol "Catat via Telegram", dan avatar di kanan.
  - Konten berupa grid 12 kolom, gap 20 px, max-width 1440 px.
- **768–1023 px:** rail tetap ada, grid 6 kolom.
- **< 768 px:**
  - rail disembunyikan;
  - `TopBar` ringkas (GroupSwitcher + avatar);
  - `BottomNav` kaca menempel di bawah berisi Overview, Transaksi, tombol tengah **+** (FAB oranye → `TxFormModal`), Summary, Menu (bottom sheet berisi Kantong, Kategori, Grup, Pengaturan, Keluar);
  - padding bawah konten memperhitungkan `env(safe-area-inset-bottom)`.

**Komposisi Overview (desktop):**
- **Kolom kiri (8 kolom):**
  - kartu hero: "Halo, {nama}", nominal **Selisih bulan ini** besar, tombol primary "Catat via Telegram", lalu strip kaca berisi 4 `StatCard` (Pemasukan, Pengeluaran, Selisih, Jumlah transaksi);
  - di bawahnya, "Transaksi Terbaru" berupa baris kaca `radius-inner`.
- **Kolom kanan (4 kolom):**
  - kartu "Pengeluaran 30 hari" (`TrendChart` garis halus warna chart-1/chart-2, tooltip pill gelap);
  - kartu "Saldo per Kantong".
- **Mobile:** semua kartu ditumpuk dengan urutan hero → stat (grid 2×2) → saldo → tren → transaksi.

**Gerak & aksesibilitas:**
- transisi 150–200 ms ease-out, dimatikan saat `prefers-reduced-motion`;
- kontras teks ≥ 4.5:1 di atas kaca;
- focus ring 2 px `--color-accent`;
- semua tombol ikon punya `aria-label`.

---

## Kontrak API (dipakai Task 6–11 dan 16–20)

Semua path diawali `/api`. Kolom `*_on` = `YYYY-MM-DD`, timestamp = RFC3339.

| Method & Path | Body / Query | Response |
|---|---|---|
| `GET /config` | – | `{bot_username, dev_login}` |
| `POST /auth/telegram` | payload Login Widget `{id, first_name, last_name?, username?, photo_url?, auth_date, hash}` | `Me` + set cookie |
| `POST /auth/magic` | `{token}` | `Me` + set cookie |
| `POST /auth/dev-login` | `{telegram_id, name}` (hanya kalau `DEV_LOGIN=true`, selain itu 404) | `Me` + set cookie |
| `POST /auth/logout` | – | 204, hapus cookie |
| `GET /me` | – | `Me` |
| `PATCH /me` | `{display_name?, timezone?, period_start_day?}` | `Me` |
| `PUT /me/active-group` | `{group_id}` | `Me` |
| `GET /groups` | – | `GroupSummary[]` |
| `POST /groups` | `{name}` | `GroupSummary` |
| `PATCH /groups/:gid` | `{name}` (owner) | `GroupSummary` |
| `GET /groups/:gid/members` | – | `Member[]` |
| `DELETE /groups/:gid/members/:uid` | – | 204 |
| `GET /groups/:gid/invites` | – | `Invite[]` (aktif saja) |
| `POST /groups/:gid/invites` | `{label?}` (owner) | `Invite` |
| `DELETE /groups/:gid/invites/:token` | – (owner) | 204 |
| `GET /invites/:token` | – (publik) | `InvitePreview` |
| `POST /invites/:token/accept` | – | `GroupSummary` |
| `GET/POST /groups/:gid/wallets`, `PATCH/DELETE …/:id` | `{name, kind, initial_balance, aliases, is_default}` | `Wallet` / `Wallet[]` |
| `GET/POST /groups/:gid/categories`, `PATCH/DELETE …/:id` | `{name, kind, icon, color, keywords}` | `Category` / `Category[]` |
| `GET /groups/:gid/transactions` | `?kind&category_id&wallet_id&created_by&from&to&q&cursor&limit` | `{items: Tx[], next_cursor: string\|null}` |
| `GET /groups/:gid/transactions/:id` | – | `Tx` |
| `POST /groups/:gid/transactions` | `{kind, amount, category_id?, wallet_id?, note, occurred_on?}` | `Tx` |
| `PATCH /groups/:gid/transactions/:id` | field opsional yang sama | `Tx` |
| `DELETE /groups/:gid/transactions/:id` | – | 204 |
| `GET /groups/:gid/reports/overview` | `?from&to` | `{income, expense, net, total_balance, wallets: {id,name,kind,balance}[], recent: Tx[5]}` |
| `GET /groups/:gid/reports/summary` | `?from&to` | `{income, expense, net, expense_by_category: CategoryTotal[], income_by_category: CategoryTotal[]}` |
| `GET /groups/:gid/reports/daily` | `?kind&from&to` | `{date, total}[]` (satu per hari, termasuk 0) |

Bentuk JSON:
- `Me = {id, display_name, telegram_username, timezone, period_start_day, active_group_id, groups: GroupSummary[]}`
- `GroupSummary = {id, name, is_personal, role: "owner"|"member", member_count}`
- `Member = {user_id, display_name, telegram_username, role, joined_at}`
- `Invite = {token, url, label, expires_at}`
- `InvitePreview = {group_name, inviter_name, status: "valid"|"expired"|"used"|"revoked"}`
- `Wallet = {id, name, kind: "cash"|"bank"|"ewallet"|"other", initial_balance, aliases, is_default, balance}`
- `Category = {id, name, kind: "income"|"expense", icon, color, keywords}`
- `Tx = {id, short_id, kind, amount, note, occurred_on, source, category: {id,name,icon,color}|null, wallet: {id,name}, created_by: {id,display_name}, created_at}`
- `CategoryTotal = {category_id|null, name, icon, color, total}` (kategori null bernama `"Tanpa kategori"`)

---

### Task 1: Scaffold backend, skema DB, health check, test harness

**Files:**
- Create: `backend/Cargo.toml`, `backend/src/{main.rs,lib.rs,config.rs,error.rs,state.rs}`, `backend/migrations/0001_init.sql`, `backend/tests/common/mod.rs`, `backend/tests/api_health.rs`, `scripts/dev-db.sh`, `.env.example`
- Modify: `.gitignore` (sudah ada di root)

**Interfaces:**
- Produces:
  - `Config { database_url, bind_addr, public_url, bot_token, bot_username, webhook_secret, telegram_mode: TelegramMode{Webhook,Polling,Off}, cookie_secure: bool, dev_login: bool }` dan `Config::from_env() -> anyhow::Result<Config>`.
  - `AppState { pool: PgPool, config: Arc<Config>, bot: Arc<dyn BotApi> }`, Clone. `BotApi` didefinisikan di Task 12. Untuk sementara buat `telegram/client.rs` berisi trait kosong `pub trait BotApi: Send + Sync {}` agar kode bisa dikompilasi.
  - `AppError::{NotFound, Forbidden, Unauthorized, Validation(String), UnsupportedMediaType, Internal(anyhow::Error)}`, impl `IntoResponse` sesuai Global Constraints, `From<sqlx::Error>` (RowNotFound → NotFound), `From<anyhow::Error>`.
  - `pub type AppResult<T> = Result<T, AppError>`.
  - `build_app(state: AppState) -> axum::Router` dengan `GET /healthz → 200 "ok"`.
  - Test helper `TestApp::new(pool: PgPool) -> TestApp { router, pool }` dan `TestApp::request(method, path, body: Option<Value>, cookie: Option<&str>) -> (StatusCode, Value)`. Field `bot: Arc<RecordingBotApi>` ditambahkan di Task 12.

- [ ] **Step 1:** Repo git sudah ada (branch `feat/mvp`). Buat `scripts/dev-db.sh` (idempoten: kalau container `cashtracker-db` belum ada → `podman run -d --name cashtracker-db -e POSTGRES_USER=cashtracker -e POSTGRES_PASSWORD=cashtracker -e POSTGRES_DB=cashtracker -p 5432:5432 -v cashtracker-pgdata:/var/lib/postgresql/data docker.io/library/postgres:16`; kalau sudah ada tapi berhenti → `podman start`; lalu tunggu `pg_isready` lewat `podman exec`), dan `.env.example` berisi semua variabel `Config` dengan contoh nilai (`DATABASE_URL=postgres://cashtracker:cashtracker@localhost:5432/cashtracker`, `TELEGRAM_MODE=polling`, `COOKIE_SECURE=false`, `DEV_LOGIN=true`, `PUBLIC_URL=http://localhost:5173`).
- [ ] **Step 2:** Tulis `migrations/0001_init.sql`:

```sql
CREATE TABLE users (
  id BIGSERIAL PRIMARY KEY,
  display_name TEXT NOT NULL,
  telegram_id BIGINT UNIQUE,
  telegram_username TEXT,
  timezone TEXT NOT NULL DEFAULT 'Asia/Jakarta',
  period_start_day SMALLINT NOT NULL DEFAULT 1 CHECK (period_start_day BETWEEN 1 AND 28),
  active_group_id BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE groups (
  id BIGSERIAL PRIMARY KEY,
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  is_personal BOOLEAN NOT NULL DEFAULT false,
  owner_id BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
ALTER TABLE users ADD FOREIGN KEY (active_group_id) REFERENCES groups(id) ON DELETE SET NULL;
CREATE TABLE group_members (
  group_id BIGINT REFERENCES groups(id) ON DELETE CASCADE,
  user_id BIGINT REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK (role IN ('owner','member')),
  joined_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (group_id, user_id)
);
CREATE TABLE group_invites (
  token TEXT PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  created_by BIGINT NOT NULL REFERENCES users(id),
  label TEXT,
  expires_at TIMESTAMPTZ NOT NULL,
  used_by BIGINT REFERENCES users(id),
  used_at TIMESTAMPTZ,
  revoked_at TIMESTAMPTZ
);
CREATE TABLE sessions (
  token_hash TEXT PRIMARY KEY,           -- hex(sha256(token))
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at TIMESTAMPTZ NOT NULL
);
CREATE TABLE magic_links (
  token_hash TEXT PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at TIMESTAMPTZ NOT NULL,
  used_at TIMESTAMPTZ
);
CREATE TABLE wallets (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('cash','bank','ewallet','other')),
  initial_balance BIGINT NOT NULL DEFAULT 0,
  aliases TEXT[] NOT NULL DEFAULT '{}',
  is_default BOOLEAN NOT NULL DEFAULT false
);
CREATE UNIQUE INDEX wallets_name_uq ON wallets (group_id, lower(name));
CREATE UNIQUE INDEX wallets_default_uq ON wallets (group_id) WHERE is_default;
CREATE TABLE categories (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('income','expense')),
  icon TEXT NOT NULL DEFAULT '📦',
  color TEXT NOT NULL DEFAULT '#94a3b8',
  keywords TEXT[] NOT NULL DEFAULT '{}'
);
CREATE UNIQUE INDEX categories_name_uq ON categories (group_id, lower(name));
CREATE TABLE transactions (
  id BIGSERIAL PRIMARY KEY,
  short_id TEXT NOT NULL,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('income','expense')),
  amount BIGINT NOT NULL CHECK (amount > 0),
  category_id BIGINT REFERENCES categories(id) ON DELETE SET NULL,
  wallet_id BIGINT NOT NULL REFERENCES wallets(id),
  note TEXT NOT NULL DEFAULT '',
  occurred_on DATE NOT NULL,
  source TEXT NOT NULL CHECK (source IN ('telegram','web')),
  raw_text TEXT,
  created_by BIGINT NOT NULL REFERENCES users(id),
  updated_by BIGINT REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (group_id, short_id)
);
CREATE INDEX transactions_list_idx ON transactions (group_id, occurred_on DESC, id DESC);
CREATE TABLE pending_prompts (
  id BIGSERIAL PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('category','keyword')),
  payload JSONB NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL
);
CREATE TABLE tg_updates (update_id BIGINT PRIMARY KEY, received_at TIMESTAMPTZ NOT NULL DEFAULT now());
```

- [ ] **Step 3:** Tulis test `health_ok` di `tests/api_health.rs` menggunakan `#[sqlx::test(migrations = "./migrations")]`. Assert `GET /healthz` → 200.
- [ ] **Step 4:** Jalankan `./scripts/dev-db.sh && cd backend && cargo test --test api_health`. Expected: FAIL (kompilasi gagal, `build_app` belum ada).
- [ ] **Step 5:** Implementasikan `config.rs`, `error.rs`, `state.rs`, `lib.rs` (`build_app`), `main.rs`, dan `tests/common/mod.rs`. `main.rs` menjalankan `sqlx::migrate!()` lalu serve di `bind_addr` (default `0.0.0.0:8080`).
- [ ] **Step 6:** Jalankan `cargo test --test api_health`. Expected: PASS.
- [ ] **Step 7:** Commit: `git add -A && git commit -m "backend scaffold, schema, health check"`

---

### Task 2: Parser nominal

**Files:**
- Create: `backend/src/parser/mod.rs`, `backend/src/parser/amount.rs`

**Interfaces:**
- Produces:
  - `pub fn parse_amount_token(token: &str) -> Option<i64>`: menerima satu token angka (mis. `"1,5jt"`, `"rp25.000"`).
  - `pub fn extract_amount(line: &str) -> Option<(i64, String)>`: mengembalikan nominal dan sisa teks (token nominal dibuang, spasi dirapikan).

Aturan:
- Pencocokan case-insensitive dengan regex `(?i)(rp\.?\s*)?(\d+(?:[.,]\d+)*)\s*(rb|ribu|k|jt|juta)?\b`.
- **Dengan suffix:** `rb/ribu/k` ×1.000, `jt/juta` ×1.000.000. Satu pemisah `.` atau `,` diperlakukan sebagai desimal (`1,5jt`, `1.5 juta`). Kalau ada >1 pemisah, semua dianggap pemisah ribuan. Hasil dibulatkan ke rupiah.
- **Tanpa suffix:** pola `^\d{1,3}([.,]\d{3})+$` berarti pemisah ribuan. Akhiran `,\d{1,2}` dibuang sebagai sen. Selain itu digit biasa.
- **Pilihan kandidat:** kalau ada kandidat yang punya suffix atau prefix `rp`, ambil yang **terakhir** di antaranya. Kalau tidak ada, ambil angka terakhir.
- Hasil 0 atau > 1_000_000_000_000 dianggap `None`.

- [ ] **Step 1:** Tulis test tabel `amount_cases` di `amount.rs` (`#[cfg(test)]`):

```rust
let cases = [
  ("25rb", Some(25_000)), ("25 ribu", Some(25_000)), ("25k", Some(25_000)),
  ("1,5jt", Some(1_500_000)), ("1.5 juta", Some(1_500_000)), ("2jt", Some(2_000_000)),
  ("Rp25.000", Some(25_000)), ("rp 25.000,00", Some(25_000)), ("25000", Some(25_000)),
  ("1.250.000", Some(1_250_000)), ("0", None), ("abc", None),
];
for (inp, exp) in cases { assert_eq!(parse_amount_token(inp), exp, "{inp}"); }
```

Tambahkan juga test `extract_cases`:
- `extract_amount("makan siang 25 ribu") == Some((25_000, "makan siang".into()))`
- `extract_amount("beli 2 kopi 36rb") == Some((36_000, "beli 2 kopi".into()))`
- `extract_amount("kopi 2 gelas 36000") == Some((36_000, "kopi 2 gelas".into()))`
- `extract_amount("25 kopi") == Some((25, "kopi".into()))`
- `extract_amount("makan siang") == None`

- [ ] **Step 2:** Jalankan `cargo test parser::amount`. Expected: FAIL (fungsi belum ada).
- [ ] **Step 3:** Implementasikan kedua fungsi sesuai aturan di atas. Regex dikompilasi sekali dengan `std::sync::LazyLock`.
- [ ] **Step 4:** Jalankan `cargo test parser::amount`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "parser: amount extraction"`

---

### Task 3: Parser pesan (pemisahan item, kategori, kantong, catatan)

**Files:**
- Create: `backend/src/domain/types.rs`, `backend/src/parser/matcher.rs`
- Modify: `backend/src/parser/mod.rs`

**Interfaces:**
- Consumes: `extract_amount` (Task 2).
- Produces (`domain/types.rs`):
  - `TxKind { Income, Expense }`, `WalletKind { Cash, Bank, Ewallet, Other }`, `Role { Owner, Member }`, `Source { Telegram, Web }`.
  - Masing-masing serde `rename_all = "lowercase"` dengan `as_str()` dan `FromStr` (disimpan sebagai TEXT).
- Produces (`parser`):
  - `pub struct CategoryRef { pub id: i64, pub kind: TxKind, pub keywords: Vec<String> }`
  - `pub struct WalletRef { pub id: i64, pub name: String, pub aliases: Vec<String> }`
  - `pub struct ParseContext<'a> { pub categories: &'a [CategoryRef], pub wallets: &'a [WalletRef] }`
  - `#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] pub struct ParsedTx { pub kind: TxKind, pub amount: i64, pub note: String, pub category_id: Option<i64>, pub wallet_id: Option<i64>, pub raw: String }`
  - `pub enum ParseOutcome { Parsed(ParsedTx), NoAmount { raw: String } }`
  - `pub fn parse_message(text: &str, ctx: &ParseContext) -> Vec<ParseOutcome>`
  - `pub fn learnable_keyword(note: &str, ctx: &ParseContext) -> Option<String>`

Aturan:
1. **Pemisahan item:** pisah per baris, lalu per koma yang **tidak** diapit dua digit. Item kosong dibuang.
2. **Income:** item yang diawali `+` dipaksa menjadi income (tanda `+` dibuang).
3. **Pencocokan kata:** teks di-lowercase lalu di-tokenize per kata (pemisahnya karakter non-alfanumerik). Sebuah keyword (boleh multi-kata) cocok kalau urutan tokennya muncul berurutan di teks. Jadi `air` tidak cocok dengan `airpods`.
4. **Kantong:** cocokkan nama dan alias kantong. Token yang cocok dibuang dari catatan, begitu juga token tepat sebelumnya kalau termasuk `{pake, pakai, via, dari, pk, dengan}`. Kalau tidak cocok, `wallet_id = None`.
5. **Kategori:** keyword yang cocok dengan jumlah token terbanyak menang. Kalau seri, pilih yang karakternya terpanjang, lalu id kategori terkecil.
   - Item `+`: abaikan kategori expense.
   - Kind = kind kategori yang cocok. Kalau tidak ada kategori yang cocok: Income kalau `+`, selain itu Expense, dengan `category_id = None`.
6. **Catatan:** sisa teks setelah nominal dan kantong dibuang, spasi dirapikan, huruf pertama dikapitalisasi. Kalau kosong, isi dengan nama kategori (diisi belakangan oleh pemanggil), jadi di sini biarkan `""`.
7. **`learnable_keyword`:** token catatan (lowercase) dikurangi stopword `{bayar, beli, buat, untuk, di, ke, dan, yang, pake, pakai, sama, the}` dan alias/nama kantong, lalu digabung dengan spasi. Kalau kosong → `None`.

- [ ] **Step 1:** Tulis test di `parser/mod.rs` dengan fixture: kategori 1 Makanan (expense, `["makan","kopi","nasi padang"]`), 2 Transportasi (expense, `["parkir","bensin"]`), 3 Gaji (income, `["gaji"]`), 4 Penjualan (income, `["jual"]`), 5 Tagihan (expense, `["air","listrik"]`); kantong 10 Tunai (`["tunai","cash"]`), 11 GoPay (`["gopay"]`).
  - `two_items_comma`: `"kopi 18rb, parkir 5rb"` → 2 Parsed: (Expense, 18_000, "Kopi", Some(1)) dan (Expense, 5_000, "Parkir", Some(2)).
  - `decimal_comma_not_split`: `"jual lemari 1,5jt"` → 1 Parsed (Income, 1_500_000, "Jual lemari", Some(4)).
  - `newline_split`: `"kopi 18rb\nbensin 20rb"` → 2 item.
  - `wallet_and_connector`: `"makan 30rb pake gopay"` → wallet Some(11), note "Makan".
  - `plus_forces_income`: `"+500rb kopi"` → kind Income, category None.
  - `longest_keyword_wins`: `"nasi padang makan 20rb"` → category Some(1) (keyword `nasi padang`).
  - `word_boundary`: `"airpods 2jt"` → category None, kind Expense.
  - `no_amount`: `"halo bot"` → `[NoAmount{raw:"halo bot"}]`.
  - `learnable`: `learnable_keyword("Bayar arisan", ctx) == Some("arisan")`, `learnable_keyword("bayar pake gopay", ctx) == None`.
- [ ] **Step 2:** Jalankan `cargo test parser::`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan `types.rs`, `matcher.rs` (`tokenize`, `find_phrase`), `parse_message`, dan `learnable_keyword`.
- [ ] **Step 4:** Jalankan `cargo test parser::`. Expected: PASS (termasuk test Task 2).
- [ ] **Step 5:** Commit: `git commit -am "parser: message parsing with keyword/wallet matching"`

---

### Task 4: Periode, format rupiah, token acak

**Files:**
- Create: `backend/src/domain/period.rs`, `backend/src/util.rs`

**Interfaces:**
- Produces:
  - `pub enum Period { Day, Week, Month, Year }`
  - `pub fn range(p: Period, today: NaiveDate, start_day: u32) -> (NaiveDate, NaiveDate)`: rentang inklusif. Minggu dimulai Senin. Bulan dimulai di tanggal `start_day`: kalau `today.day() >= start_day` mulai bulan ini, selain itu bulan lalu, dan berakhir sehari sebelum `start_day` bulan berikutnya. Tahun = 1 Jan–31 Des.
  - `pub fn today_in(tz: &str, now: DateTime<Utc>) -> NaiveDate`: tz tidak valid → pakai `Asia/Jakarta`.
  - `pub fn format_rupiah(v: i64) -> String`
  - `pub fn random_token() -> String`: 32 byte, base64url tanpa padding.
  - `pub fn sha256_hex(s: &str) -> String`
  - `pub fn new_short_id() -> String`: 5 karakter `[a-z0-9]`.

- [ ] **Step 1:** Tulis test:
  - `month_default`: `range(Month, 2026-12-24, 1) == (2026-12-01, 2026-12-31)`
  - `month_payday_before`: `range(Month, 2026-12-24, 25) == (2026-11-25, 2026-12-24)`
  - `month_payday_after`: `range(Month, 2026-12-25, 25) == (2026-12-25, 2027-01-24)`
  - `week_monday`: `range(Week, 2026-12-24 /*Kamis*/, 1) == (2026-12-21, 2026-12-27)`
  - `day`: `range(Day, d, 1) == (d, d)`
  - `year`: `range(Year, d, 1) == (2026-01-01, 2026-12-31)`
  - `tz_late_evening`: `today_in("Asia/Jakarta", 2026-12-24T16:30:00Z) == 2026-12-24`
  - `tz_after_midnight`: `today_in("Asia/Jakarta", 2026-12-24T17:30:00Z) == 2026-12-25`
  - `rupiah`: `format_rupiah(18000) == "Rp18.000"`, `format_rupiah(0) == "Rp0"`, `format_rupiah(-5000) == "-Rp5.000"`, `format_rupiah(1500000) == "Rp1.500.000"`
  - `short_id_shape`: 100 kali panggil, semua cocok dengan `^[a-z0-9]{5}$`.
- [ ] **Step 2:** Jalankan `cargo test period util`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test period util`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "period ranges, rupiah format, tokens"`

---

### Task 5: Domain user, grup, seed default

**Files:**
- Create: `backend/src/domain/{mod.rs,seed.rs,users.rs,groups.rs}`
- Test: `backend/tests/domain_users_groups.rs`

**Interfaces:**
- Consumes: `types::Role`.
- Produces:
  - `users::User { id, display_name, telegram_id: Option<i64>, telegram_username: Option<String>, timezone, period_start_day: i16, active_group_id: i64 }`
  - `users::TelegramIdentity { id: i64, first_name: String, last_name: Option<String>, username: Option<String> }`
  - `users::upsert_from_telegram(pool, &TelegramIdentity) -> AppResult<(User, bool /*created*/)>`: user baru dibuat dalam satu transaksi DB bersama grup Personal bernama `"Personal"`, member owner, seed, dan `active_group_id`. Untuk user lama, `telegram_username` diperbarui. `display_name` = first_name + last_name.
  - `users::get(pool, id) -> AppResult<User>`, `users::find_by_telegram_id(pool, tg_id) -> AppResult<Option<User>>`
  - `users::update_profile(pool, id, ProfilePatch{display_name: Option<String>, timezone: Option<String>, period_start_day: Option<i16>}) -> AppResult<User>`. Validasi: nama 1..=64 karakter, tz harus bisa di-parse `chrono_tz`, start_day 1..=28. Selain itu `Validation`.
  - `users::set_active_group(pool, user_id, group_id) -> AppResult<()>`: kalau bukan anggota → NotFound.
  - `groups::GroupSummary { id, name, is_personal, role: Role, member_count: i64 }` (Serialize)
  - `groups::require_member(pool, group_id, user_id) -> AppResult<Role>` (NotFound kalau bukan anggota)
  - `groups::require_owner(pool, group_id, user_id) -> AppResult<()>` (Forbidden kalau hanya member)
  - `groups::list_for_user(pool, user_id) -> AppResult<Vec<GroupSummary>>`: Personal di urutan pertama, lalu urut nama.
  - `groups::create_shared(pool, owner_id, name) -> AppResult<GroupSummary>`: ikut di-seed.
  - `groups::rename(pool, group_id, name) -> AppResult<GroupSummary>`
  - `groups::Member { user_id, display_name, telegram_username, role, joined_at }` dan `groups::list_members(pool, group_id) -> AppResult<Vec<Member>>`
  - `groups::remove_member(pool, group_id, actor_id, target_id) -> AppResult<()>`. Aturan:
    - owner boleh mengeluarkan siapa pun kecuali dirinya;
    - member hanya boleh mengeluarkan dirinya sendiri (keluar), selain itu Forbidden;
    - owner yang mencoba keluar → `Validation("Owner tidak bisa keluar dari grupnya sendiri.")`;
    - kalau grup aktif target = grup ini, kembalikan grup aktifnya ke grup Personal.
  - `seed::seed_group(conn: &mut PgConnection, group_id) -> AppResult<()>`: membuat kantong `Tunai` (cash, aliases `["tunai","cash"]`, default) dan kategori berikut:

| Kategori | kind | icon | keywords |
|---|---|---|---|
| Makanan & Minuman | expense | 🍜 | makan, makanan, nasi, kopi, ngopi, minum, sarapan, jajan, snack, bakso, mie, ayam, gofood, grabfood, shopeefood, resto, warteg |
| Transportasi | expense | 🚗 | bensin, parkir, tol, ojek, ojol, gojek, grab, taksi, kereta, krl, mrt, busway, transjakarta, angkot, servis motor |
| Belanja | expense | 🛍️ | belanja, indomaret, alfamart, supermarket, shopee, tokopedia, baju, sepatu |
| Tagihan | expense | 🧾 | listrik, pln, token listrik, air, pdam, internet, wifi, indihome, pulsa, kuota, bpjs, cicilan, kartu kredit |
| Rumah Tangga | expense | 🏠 | sabun, deterjen, gas, galon, laundry, sewa, kos, kontrakan |
| Hiburan | expense | 🎮 | nonton, bioskop, netflix, spotify, game, liburan |
| Kesehatan | expense | 💊 | obat, dokter, apotek, rumah sakit, klinik, vitamin |
| Pendidikan | expense | 📚 | buku, kursus, sekolah, spp, kuliah |
| Sosial & Donasi | expense | 🤝 | sedekah, zakat, infaq, donasi, kondangan, kado |
| Lainnya | expense | 📦 | – |
| Gaji | income | 💼 | gaji, salary, thr |
| Bonus | income | 🎁 | bonus, insentif, cashback |
| Penjualan | income | 🏷️ | jual, penjualan, laku, omzet |
| Pemasukan Lain | income | 💰 | refund, dikasih, transfer masuk |

- [ ] **Step 1:** Tulis test (`#[sqlx::test]`):
  - `new_telegram_user_gets_personal_group_and_seed`: upsert → `created == true`, `list_for_user` berisi 1 grup `is_personal`, role Owner, dengan 14 kategori dan 1 kantong default.
  - `upsert_is_idempotent`: upsert dua kali → `created == false` di panggilan kedua, jumlah user tetap 1.
  - `seed_keywords_unique`: tidak ada keyword yang muncul di dua kategori seed.
  - `member_cannot_remove_other`: owner A, member B dan C di grup shared → `remove_member(g, B, C)` menghasilkan Forbidden.
  - `owner_cannot_leave`: hasil Validation.
  - `leaving_resets_active_group`: B aktif di grup g lalu keluar → `active_group_id` B = grup Personal B.
  - `set_active_group_non_member`: hasil NotFound.
  - `profile_validation`: `period_start_day = 29` → Validation, `timezone = "Mars/Base"` → Validation.
- [ ] **Step 2:** Jalankan `cargo test --test domain_users_groups`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test --test domain_users_groups`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "domain: users, groups, default seed"`

---

### Task 6: Autentikasi (session, Telegram Login, magic link, dev login) dan `/api/me`

**Files:**
- Create: `backend/src/domain/sessions.rs`, `backend/src/telegram/login.rs`, `backend/src/api/{mod.rs,extract.rs,auth.rs,me.rs}`
- Test: `backend/tests/api_auth.rs`

**Interfaces:**
- Consumes: `users::*`, `groups::list_for_user`, `util::{random_token, sha256_hex}`.
- Produces:
  - `sessions::create(pool, user_id) -> AppResult<String /*token*/>`: TTL 30 hari, yang disimpan hanya hash-nya.
  - `sessions::user_for_token(pool, token) -> AppResult<Option<i64>>`: session kedaluwarsa → None.
  - `sessions::delete(pool, token)`
  - `sessions::create_magic_link(pool, user_id) -> AppResult<String>`: TTL 10 menit.
  - `sessions::consume_magic_link(pool, token) -> AppResult<i64>`: sekali pakai. Kedaluwarsa atau sudah dipakai → Unauthorized.
  - `login::verify_login_widget(payload: &BTreeMap<String, String>, bot_token: &str, now: i64) -> bool`. Algoritma Telegram:
    - `data_check_string` = semua pasangan `key=value` kecuali `hash`, diurutkan per key dan digabung dengan `\n`;
    - `secret = SHA256(bot_token)`;
    - valid kalau `hex(HMAC_SHA256(secret, data_check_string)) == hash` **dan** `now - auth_date <= 86400`.
  - Extractor `CurrentUser { user: User }`: baca cookie `ct_session`. Tidak ada/tidak valid → 401.
  - Extractor `JsonOnly`: untuk method selain GET/DELETE, kalau content-type bukan `application/json` → 415. Dipasang sebagai middleware di router `/api`.
  - `api::router() -> Router<AppState>` di-nest ke `/api` oleh `build_app`.
  - Builder JSON `Me` (lihat Kontrak API).
  - Endpoint: `GET /config`, `POST /auth/telegram`, `/auth/magic`, `/auth/dev-login`, `/auth/logout`, `GET/PATCH /me`, `PUT /me/active-group`.

- [ ] **Step 1:** Tulis test:
  - Unit test di `login.rs` → `widget_hash_valid`. Buat payload `{id:"42", first_name:"Dys", auth_date:<now>}`, hitung hash dengan algoritma di atas memakai token `"123:ABC"`. Assert `true`. Ubah satu field → `false`. `auth_date` 2 hari lalu → `false`.
  - `api_auth.rs`:
    - `telegram_login_creates_user_and_sets_cookie`: POST payload valid (dibuat dengan bot token dari config test) → 200, header `set-cookie` mengandung `ct_session=` dan `HttpOnly` dan `SameSite=Strict`, body `groups.len() == 1`.
    - `telegram_login_bad_hash_401`
    - `me_requires_session_401`
    - `magic_link_single_use`: buat link lewat domain → POST pertama 200, POST kedua 401.
    - `dev_login_disabled_404`: config `dev_login = false` → 404.
    - `mutation_requires_json_415`: `PATCH /api/me` dengan `text/plain` → 415.
    - `patch_me_updates_period_start_day`
    - `switch_active_group_non_member_404`
- [ ] **Step 2:** Jalankan `cargo test --test api_auth login::`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan. Tambahkan juga helper `TestApp::login(telegram_id: i64, name: &str) -> (User, String /*cookie header*/)` di `tests/common` yang memanggil `users::upsert_from_telegram` + `sessions::create`, untuk dipakai task berikutnya.
- [ ] **Step 4:** Jalankan `cargo test --test api_auth login::`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "auth: sessions, telegram login, magic link, /api/me"`

---

### Task 7: Kantong (wallets)

**Files:**
- Create: `backend/src/domain/wallets.rs`, `backend/src/api/wallets.rs`
- Test: `backend/tests/api_wallets.rs`

**Interfaces:**
- Consumes: `groups::require_member`, `CurrentUser`.
- Produces:
  - `wallets::Wallet { id, group_id, name, kind: WalletKind, initial_balance: i64, aliases: Vec<String>, is_default: bool, balance: i64 }` (Serialize, `group_id` tidak diserialisasi).
  - `wallets::WalletInput { name: String, kind: WalletKind, initial_balance: i64, aliases: Vec<String>, is_default: bool }`
  - `wallets::list(pool, gid) -> AppResult<Vec<Wallet>>`: saldo = initial + Σincome − Σexpense, dihitung dengan satu query `LEFT JOIN … GROUP BY`. Urutan: default dulu, lalu nama.
  - `wallets::get(pool, gid, id) -> AppResult<Wallet>` (NotFound kalau id ada di grup lain)
  - `wallets::create(pool, gid, WalletInput) -> AppResult<Wallet>`
  - `wallets::update(pool, gid, id, WalletInput) -> AppResult<Wallet>`
  - `wallets::delete(pool, gid, id) -> AppResult<()>`: memindahkan transaksinya ke kantong default dalam satu transaksi DB. Menghapus kantong default → `Validation("Kantong utama tidak bisa dihapus.")`.
  - `wallets::default_id(pool, gid) -> AppResult<i64>`
  - `wallets::refs(pool, gid) -> AppResult<Vec<WalletRef>>` (untuk parser)
  - Aturan: alias di-lowercase, di-trim, dan dibuang duplikatnya. Nama kosong → `Validation("Nama kantong wajib diisi.")`. Nama duplikat (unique index) → `Validation("Nama kantong sudah dipakai.")`. Set `is_default = true` → yang lain dijadikan false dalam satu transaksi DB. Kantong default tidak bisa diubah ke `is_default = false` langsung (abaikan field itu).
  - Route `GET/POST /groups/:gid/wallets`, `PATCH/DELETE /groups/:gid/wallets/:id`.

- [ ] **Step 1:** Tulis test:
  - `list_seeded_wallet`: 1 kantong `Tunai`, balance 0.
  - `create_and_set_default_moves_flag`: buat `BCA` dengan `is_default: true` → hanya BCA yang default.
  - `balance_includes_transactions`: insert transaksi lewat SQL langsung (income 100_000, expense 30_000) ke BCA dengan `initial_balance` 50_000 → balance 120_000.
  - `delete_moves_transactions_to_default`
  - `delete_default_422`
  - `non_member_404`: user lain mengakses `/groups/:gid/wallets` → 404.
  - `wallet_of_other_group_404`: `PATCH /groups/A/wallets/<id milik grup B>` oleh anggota A dan B → 404.
- [ ] **Step 2:** Jalankan `cargo test --test api_wallets`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test --test api_wallets`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "wallets domain + api"`

---

### Task 8: Kategori dengan validasi keyword

**Files:**
- Create: `backend/src/domain/categories.rs`, `backend/src/api/categories.rs`
- Test: `backend/tests/api_categories.rs`

**Interfaces:**
- Produces:
  - `categories::Category { id, name, kind: TxKind, icon, color, keywords: Vec<String> }`
  - `categories::CategoryInput { name, kind, icon: Option<String>, color: Option<String>, keywords: Vec<String> }`
  - `categories::list(pool, gid) -> AppResult<Vec<Category>>`: urut kind (expense dulu), lalu nama.
  - `categories::get(pool, gid, id) -> AppResult<Category>`
  - `categories::create`, `update(pool, gid, id, CategoryInput)`, `delete(pool, gid, id)`: delete membuat transaksinya menjadi `category_id = NULL` (FK `ON DELETE SET NULL`).
  - `categories::add_keyword(pool, gid, category_id, keyword: &str) -> AppResult<()>`: lewat validasi yang sama.
  - `categories::refs(pool, gid) -> AppResult<Vec<CategoryRef>>`
  - Validasi keyword:
    - lowercase, trim, buang yang kosong dan duplikat;
    - maksimal 30 per kategori → `Validation("Maksimal 30 keyword per kategori.")`;
    - keyword yang sudah ada di kategori lain dalam grup yang sama → `Validation("Keyword \"{kw}\" sudah digunakan di kategori \"{name}\".")`.
  - Nama kosong → `Validation("Nama kategori wajib diisi.")`. Nama duplikat → `Validation("Nama kategori sudah dipakai.")`.
  - `color` harus cocok dengan `^#[0-9a-fA-F]{6}$`.

- [ ] **Step 1:** Tulis test:
  - `list_seeded_14`
  - `create_with_keywords_normalized`: `["  Gym", "gym", "Lari"]` → `["gym","lari"]`
  - `duplicate_keyword_other_category_422`: buat kategori dengan keyword `kopi` → 422, pesan mengandung `Makanan & Minuman`.
  - `same_keyword_other_group_ok`
  - `delete_nulls_transactions`
  - `category_other_group_404`
- [ ] **Step 2:** Jalankan `cargo test --test api_categories`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test --test api_categories`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "categories domain + api with keyword validation"`

---

### Task 9: Transaksi

**Files:**
- Create: `backend/src/domain/transactions.rs`, `backend/src/api/transactions.rs`
- Test: `backend/tests/api_transactions.rs`

**Interfaces:**
- Consumes: `wallets::{get, default_id}`, `categories::get`, `util::new_short_id`, `period::today_in`.
- Produces:
  - `transactions::TxView { id, short_id, kind: TxKind, amount: i64, note: String, occurred_on: NaiveDate, source: Source, category: Option<CategoryBrief{id,name,icon,color}>, wallet: WalletBrief{id,name}, created_by: UserBrief{id,display_name}, created_at: DateTime<Utc> }` (Serialize sesuai `Tx`)
  - `transactions::NewTx { kind, amount, category_id: Option<i64>, wallet_id: Option<i64>, note: String, occurred_on: NaiveDate, source: Source, raw_text: Option<String>, created_by: i64 }`
  - `transactions::create(pool, gid, NewTx) -> AppResult<TxView>`. Validasi:
    - `amount > 0`, selain itu `Validation("Jumlah harus lebih dari 0.")`;
    - kategori harus ada di grup yang sama dan kind-nya sama, selain itu `Validation("Kategori tidak valid.")`;
    - kantong harus ada di grup yang sama, selain itu `Validation("Kantong tidak valid.")`;
    - `wallet_id = None` → pakai kantong default;
    - `short_id` di-generate ulang kalau bentrok (maksimal 5 percobaan).
  - `transactions::TxFilter { kind, category_id, wallet_id, created_by, from, to, q: Option<String>, cursor: Option<String>, limit: Option<i64> }`
  - `transactions::list(pool, gid, &TxFilter) -> AppResult<TxPage { items: Vec<TxView>, next_cursor: Option<String> }>`:
    - urutan `occurred_on DESC, id DESC`;
    - cursor berformat `"{occurred_on}_{id}"`;
    - limit default 50, maksimal 200;
    - `q` dicocokkan ILIKE ke `note` atau nama kategori.
  - `transactions::get(pool, gid, id)`, `get_by_short_id(pool, gid, short_id) -> AppResult<Option<TxView>>`
  - `transactions::TxPatch { kind, amount, category_id: Option<Option<i64>>, wallet_id, note, occurred_on }` (semua opsional) dan `update(pool, gid, id, TxPatch, actor_id) -> AppResult<TxView>`: validasi sama dengan create, mengisi `updated_by` dan `updated_at`. Kalau kind berubah dan kategori lama berbeda kind, kategori di-set NULL.
  - `transactions::delete(pool, gid, id) -> AppResult<()>`
  - `transactions::latest_by_user(pool, gid, user_id) -> AppResult<Option<TxView>>`
  - API POST: `occurred_on` default = `today_in(user.timezone, Utc::now())`, `source = Web`.

- [ ] **Step 1:** Tulis test:
  - `create_defaults_wallet_and_date`
  - `amount_zero_422`
  - `category_from_other_group_422`
  - `income_with_expense_category_422`
  - `list_filters_and_cursor`: buat 60 transaksi → halaman 1 berisi 50 dengan `next_cursor`, halaman 2 berisi 10 dengan `next_cursor = null`, dan tidak ada id duplikat. Filter `kind=income` dan `q=kopi` bekerja.
  - `member_can_edit_others_tx_sets_updated_by`
  - `patch_tx_via_other_group_path_404`: tx milik grup B, `PATCH /groups/A/transactions/:id` oleh user yang anggota A dan B → 404.
  - `delete_204_then_404`
- [ ] **Step 2:** Jalankan `cargo test --test api_transactions`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test --test api_transactions`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "transactions domain + api"`

---

### Task 10: Laporan (overview & summary)

**Files:**
- Create: `backend/src/domain/reports.rs`, `backend/src/api/reports.rs`
- Test: `backend/tests/api_reports.rs`

**Interfaces:**
- Produces:
  - `reports::Totals { income: i64, expense: i64, net: i64 }` dan `reports::totals(pool, gid, from, to) -> AppResult<Totals>`
  - `reports::CategoryTotal { category_id: Option<i64>, name, icon, color, total: i64 }` dan `reports::by_category(pool, gid, kind, from, to) -> AppResult<Vec<CategoryTotal>>`: urut total desc. Kategori NULL → name `"Tanpa kategori"`, icon `"❔"`, color `"#94a3b8"`.
  - `reports::DailyTotal { date: NaiveDate, total: i64 }` dan `reports::daily(pool, gid, kind, from, to) -> AppResult<Vec<DailyTotal>>`: satu baris per hari di rentang (hari kosong = 0, pakai `generate_series`).
  - Route `GET /groups/:gid/reports/overview?from&to`, `/summary?from&to`, dan `/daily?kind&from&to`. `from`/`to` wajib (422 kalau tidak ada). Overview memakai `wallets::list` + `transactions::list(limit 5)`.

- [ ] **Step 1:** Tulis test `daily_fills_empty_days` (rentang 3 hari, transaksi hanya di hari ke-2 → `[0, x, 0]`), `overview_numbers` (income 5jt, expense 25rb + 18rb di rentang, 1 expense di luar rentang → income 5_000_000, expense 43_000, net 4_957_000, `recent.len() == 3`), `summary_groups_null_category`, dan `missing_range_422`.
- [ ] **Step 2:** Jalankan `cargo test --test api_reports`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test --test api_reports`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "reports: overview and summary"`

---

### Task 11: API grup & undangan

**Files:**
- Create: `backend/src/domain/invites.rs`, `backend/src/api/groups.rs`
- Test: `backend/tests/api_groups.rs`

**Interfaces:**
- Consumes: `groups::*`, `users::set_active_group`, `util::random_token`.
- Produces:
  - `invites::Invite { token, url, label: Option<String>, expires_at }`, dengan `url = "{public_url}/undangan/{token}"`
  - `invites::create(pool, cfg, gid, actor, label) -> AppResult<Invite>`: hanya owner; grup Personal → `Validation("Grup Personal tidak bisa mengundang anggota.")`; berlaku 24 jam.
  - `invites::list_active(pool, cfg, gid)`, `invites::revoke(pool, gid, token)`
  - `invites::preview(pool, token) -> AppResult<InvitePreview>`: token tidak dikenal → NotFound.
  - `invites::accept(pool, token, user_id) -> AppResult<GroupSummary>`. Aturan:
    - status harus `valid`, selain itu `Validation("Link undangan sudah tidak berlaku.")`;
    - kalau sudah menjadi anggota → `Validation("Kamu sudah menjadi anggota grup ini.")` dan link **tidak** dipakai;
    - kalau valid: tambahkan sebagai member, tandai `used_by`/`used_at`, lalu set grup aktif user ke grup ini. Semua dalam satu transaksi DB.
  - Route sesuai Kontrak API. `DELETE /groups/:gid/members/:uid` memanggil `groups::remove_member`.

- [ ] **Step 1:** Tulis test:
  - `create_group_seeded_and_owner`
  - `invite_flow`: owner A membuat invite → `preview` valid → B accept → B menjadi member dan grup aktif B = g → `preview` berstatus `used` → C accept → 422.
  - `invite_personal_422`
  - `member_cannot_create_invite_403`
  - `revoked_invite_422_on_accept`
  - `expired_invite`: set `expires_at` lewat SQL ke masa lalu → preview berstatus `expired`.
  - `already_member_does_not_consume`
  - `member_leave_204`
- [ ] **Step 2:** Jalankan `cargo test --test api_groups`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `cargo test --test api_groups`. Expected: PASS.
- [ ] **Step 5:** Commit: `git commit -am "groups and invites api"`

---

### Task 12: Plumbing Telegram (tipe, klien, webhook, polling, dedup)

**Files:**
- Create: `backend/src/telegram/{mod.rs,types.rs,client.rs,webhook.rs,polling.rs,handler.rs}`
- Modify: `backend/src/main.rs`, `backend/src/lib.rs`, `backend/tests/common/mod.rs`
- Test: `backend/tests/bot_webhook.rs`

**Interfaces:**
- Produces:
  - `types.rs` (serde, field opsional `#[serde(default)]`):
    - `Update { update_id: i64, message: Option<Message>, callback_query: Option<CallbackQuery> }`
    - `Message { message_id: i64, from: Option<TgUser>, chat: Chat, text: Option<String>, date: i64 }`
    - `Chat { id: i64, r#type: String }`
    - `TgUser { id: i64, first_name: String, last_name: Option<String>, username: Option<String> }`
    - `CallbackQuery { id: String, from: TgUser, message: Option<Message>, data: Option<String> }`
  - `client.rs`:
    - `pub enum InlineButton { Callback { text: String, data: String }, Url { text: String, url: String } }`
    - `pub type Keyboard = Vec<Vec<InlineButton>>;`
    - Trait (via `#[async_trait]`):
      ```rust
      pub trait BotApi: Send + Sync {
          async fn send_message(&self, chat_id: i64, text: &str, kb: Option<Keyboard>) -> anyhow::Result<i64>;
          async fn edit_message(&self, chat_id: i64, message_id: i64, text: &str, kb: Option<Keyboard>) -> anyhow::Result<()>;
          async fn answer_callback(&self, callback_id: &str, text: Option<&str>) -> anyhow::Result<()>;
      }
      ```
    - `HttpBotApi::new(token)` memanggil `https://api.telegram.org/bot{token}/{sendMessage|editMessageText|answerCallbackQuery}` (JSON, `reply_markup.inline_keyboard`) dan `get_updates(offset, timeout) -> Vec<Update>` (bukan bagian trait).
    - `RecordingBotApi` (dipakai test, `pub` di modul `telegram::client`) mencatat `Vec<Sent { kind: Send|Edit|Answer, chat_id, message_id, text, kb }>`, dengan `message_id` yang increment, plus `fn take(&self) -> Vec<Sent>`.
  - `handler::handle_update(state: &AppState, update: Update) -> anyhow::Result<()>`: untuk task ini cukup mengabaikan chat non-`private` dan update tanpa `from`.
  - `webhook.rs`: `POST /telegram/webhook`. Header `X-Telegram-Bot-Api-Secret-Token` harus sama dengan `webhook_secret`, selain itu 401. Lalu `INSERT INTO tg_updates … ON CONFLICT DO NOTHING`. Kalau 0 baris (duplikat) → langsung 200 tanpa diproses. Selain itu panggil `handle_update`. Error di-log dan tetap dibalas 200 (supaya Telegram tidak retry terus).
  - `polling.rs`: `pub async fn run(state: AppState, api: HttpBotApi)` berupa loop `getUpdates` (timeout 30 dengan offset) yang memakai jalur dedup yang sama (`process_update(state, update)` di-expose dari `webhook.rs`). Saat mulai, panggil `deleteWebhook`.
  - `main.rs`: kalau `TELEGRAM_MODE=polling` → `tokio::spawn(polling::run(...))`.

- [ ] **Step 1:** Tulis test:
  - `webhook_rejects_bad_secret_401`
  - `duplicate_update_processed_once`: kirim update `/start` dari user baru dua kali dengan `update_id` sama → `RecordingBotApi` hanya punya 1 pesan, dan tabel users berisi 1. Test ini baru lulus setelah Task 13. Untuk sekarang tandai `#[ignore]` dan aktifkan lagi di Task 13 Step 1. Jadi di task ini, assert `tg_updates` berisi 1 baris dan respons kedua 200.
  - `group_chat_ignored`: update dengan `chat.type = "group"` → tidak ada pesan terkirim.
- [ ] **Step 2:** Jalankan `cargo test --test bot_webhook`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan dan ganti stub `BotApi` dari Task 1.
- [ ] **Step 4:** Jalankan `cargo test --test bot_webhook`. Expected: PASS (test yang di-ignore dilewati).
- [ ] **Step 5:** Commit: `git commit -am "telegram plumbing: client, webhook, polling, dedup"`

---

### Task 13: Bot onboarding dan pencatatan transaksi

**Files:**
- Create: `backend/src/telegram/{commands.rs,callbacks.rs,format.rs,keyboards.rs,record.rs}`
- Modify: `backend/src/telegram/handler.rs`, `backend/src/state.rs` (field `clock`), `backend/tests/common/mod.rs` (`set_now`, `tg_text`, `tg_callback`)
- Test: `backend/tests/bot_record.rs`

**Interfaces:**
- Consumes: `users::upsert_from_telegram`, `sessions::create_magic_link`, `categories::refs`, `wallets::refs`, `parser::parse_message`, `transactions::{create, get, delete, update}`, `reports::totals`, `period::today_in`.
- Produces:
  - `commands::Command { Start, Help, Dashboard, Saldo, Hari, Minggu, Bulan, Undo, Hapus(String), Edit(String, String), Grup }` dan `commands::parse(text: &str) -> Option<Command>`: menerima `/cmd@AnyBot`. `Edit` memisahkan id dari sisa teks. Argumen yang hilang → `None`.
  - `callbacks::Callback`:
    ```
    TxDelete(i64)            "td:{tx}"
    TxPickCategory(i64)      "tc:{tx}"
    TxSetCategory(i64,i64)   "ts:{tx}:{cat}"
    PromptCategory(i64,i64)  "pc:{prompt}:{cat}"
    LearnKeyword(i64,bool)   "kw:{prompt}:{1|0}"
    SetGroup(i64)            "g:{group}"
    ```
    dengan `encode(&self) -> String` dan `decode(&str) -> Option<Callback>`.
  - `format::tx_line(&TxView) -> String`: `"{note} — {Rp} · {kategori|Tanpa kategori} · 💼 {kantong} [#{short_id}]"`. Kalau note kosong, pakai nama kategori.
  - `format::recorded(&[TxView], today_expense: i64) -> String`:
    - 1 transaksi: `"✅ {tx_line}\nTotal pengeluaran hari ini: {Rp}"`
    - >1 transaksi: `"✅ {n} transaksi dicatat\n• {tx_line}\n• …\nTotal pengeluaran hari ini: {Rp}"`
  - `keyboards::tx_actions(tx_id) -> Keyboard`: `[[✏️ Kategori (tc), 🗑 Hapus (td)]]`
  - `keyboards::category_picker(cats: &[Category], kind: TxKind, make: impl Fn(i64) -> Callback) -> Keyboard`: hanya kategori dengan kind tersebut, 2 per baris.
  - `record::handle_text(state, user: &User, chat_id, text) -> anyhow::Result<()>`:
    - `ParseOutcome::Parsed` dengan kategori → `transactions::create` (`source = Telegram`, `raw_text`, `occurred_on = today_in(user.timezone, now)`).
    - Semua transaksi yang tersimpan dirangkum dalam satu pesan `format::recorded`. Kalau hanya satu, sertakan `tx_actions`.
    - Item tanpa kategori ditangani di Task 14. Untuk task ini, simpan saja dengan `category_id = None`.
    - Kalau semua item `NoAmount` → kirim `"Aku belum nangkep nominalnya 🤔\nContoh: kopi 18rb, makan siang 25 ribu, +5jt gaji"`.
  - Teks `/start`:
    - user baru: `"Halo {nama}! 👋 Akunmu sudah dibuat.\nCoba ketik: kopi 18rb"`
    - user lama: `"Halo lagi, {nama}! Ketik transaksi kapan saja, mis. makan siang 25rb"`
    - keduanya dengan tombol Url `"Buka Dashboard"` → `{public_url}/auth/magic?token=…`
  - `/dashboard`: tombol yang sama dengan teks `"Link login berlaku 10 menit."`
  - `/help`: daftar perintah (sesuai `Command`) + 3 contoh pesan.
  - Pesan dari pengguna Telegram yang belum punya akun dan bukan `/start` → `"Ketik /start dulu untuk membuat akun."`
  - Callback `td` → hapus transaksi lalu edit pesan menjadi `"🗑 Dihapus: {tx_line}"`.
  - Callback `tc` → edit keyboard menjadi `category_picker` dengan `TxSetCategory`.
  - Callback `ts` → update kategori lalu edit pesan menjadi `"✅ {tx_line}"` + `tx_actions`.
  - Semua callback memverifikasi bahwa transaksi berada di grup yang user-nya masih menjadi anggota. Kalau tidak, `answer_callback("Transaksi tidak ditemukan")`. Setiap callback selalu memanggil `answer_callback`.

- [ ] **Step 1:** Aktifkan lagi `duplicate_update_processed_once` (Task 12). Tulis test (helper `tg_text(update_id, tg_user_id, text) -> Value` dan `tg_callback(...)` di `tests/common`):
  - `start_creates_account_with_dashboard_button`: tombol Url diawali `{public_url}/auth/magic?token=`.
  - `record_two_items_single_reply`: `"kopi 18rb, parkir 5rb"` → 2 baris di DB dengan `source = 'telegram'`, 1 pesan berisi `"✅ 2 transaksi dicatat"` dan `"Rp18.000"`.
  - `record_uses_jakarta_date`: jam handler di-inject. `handle_text` menerima `now: DateTime<Utc>` dari `handle_update`, dan handler membaca `state.clock`. Tambahkan `clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>` ke `AppState` (default `Utc::now`). Dengan jam `2026-12-24T17:30:00Z` → `occurred_on = 2026-12-25`.
  - `no_amount_help_reply`
  - `unknown_user_text_asks_start`
  - `callback_delete`: `td:{id}` → baris terhapus, pesan diedit diawali `"🗑 Dihapus"`.
  - `callback_on_tx_of_left_group`: user keluar dari grup lalu menekan `td` → transaksi tetap ada, `answer_callback` berisi `"Transaksi tidak ditemukan"`.
  - Unit test: `commands::parse("/edit@CashBot k3d9a 30rb") == Some(Edit("k3d9a","30rb"))`, `parse("/hapus") == None`, dan round-trip `Callback::decode(c.encode()) == Some(c)` untuk semua varian.
- [ ] **Step 2:** Jalankan `cargo test --test bot_record --test bot_webhook telegram::`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan, termasuk `clock` di `AppState` (perbarui `TestApp` supaya jamnya bisa diatur lewat `TestApp::set_now`).
- [ ] **Step 4:** Jalankan quality gate backend (`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`). Expected: semua PASS.
- [ ] **Step 5:** Commit: `git commit -am "bot: onboarding, recording, tx callbacks"`

---

### Task 14: Bot: tanya kategori dan belajar keyword

**Files:**
- Modify: `backend/src/telegram/record.rs`, `backend/src/telegram/handler.rs`
- Test: `backend/tests/bot_prompts.rs`

**Interfaces:**
- Consumes: `parser::learnable_keyword`, `categories::{list, add_keyword}`, `Callback::{PromptCategory, LearnKeyword}`.
- Produces (alur):
  1. Item `Parsed` tanpa kategori → `INSERT pending_prompts(kind='category', payload=ParsedTx JSON, expires_at = now + 24h)`, lalu kirim pesan terpisah `"Masuk kategori apa?\n{note} — {Rp}"` dengan `category_picker(kind, |c| PromptCategory(prompt_id, c))`. Transaksi lain yang punya kategori tetap disimpan seperti di Task 13.
  2. Callback `pc` → ambil prompt (milik user ini dan belum kedaluwarsa; selain itu `answer_callback("Pertanyaan ini sudah kedaluwarsa")` lalu hapus prompt) → buat transaksi → hapus prompt.
     - Kalau `learnable_keyword(note)` bernilai `Some(kw)` dan kw belum dipakai di grup: buat prompt `kind='keyword'` dengan payload `{category_id, keyword}`, lalu edit pesan menjadi `"✅ {tx_line}\nIngat \"{kw}\" → {kategori}?"` dengan tombol `[Ya (kw:{id}:1)] [Tidak (kw:{id}:0)]`.
     - Selain itu edit pesan menjadi `"✅ {tx_line}"` + `tx_actions`.
  3. Callback `kw` → jawaban `1` menjalankan `add_keyword`. Dalam kedua kasus prompt dihapus dan pesan diedit menjadi `"✅ {tx_line}"` dengan tambahan `"\n🧠 Oke, \"{kw}\" sekarang masuk {kategori}."` kalau jawabannya Ya.

- [ ] **Step 1:** Tulis test:
  - `unknown_category_prompts_and_saves_on_pick`: `"bayar arisan 200rb"` → belum ada transaksi di DB, ada 1 pesan dengan keyboard berisi kategori expense. Tekan `pc` dengan id Sosial & Donasi → 1 transaksi tersimpan dengan kategori itu, dan pesan diedit menanyakan `"Ingat \"arisan\""`.
  - `learn_keyword_yes_then_auto`: jawab `kw:…:1` → pesan `"bayar arisan 100rb"` berikutnya langsung tercatat dengan kategori Sosial & Donasi tanpa prompt.
  - `mixed_known_and_unknown`: `"kopi 18rb, arisan 200rb"` → 1 transaksi tersimpan + 1 prompt.
  - `expired_prompt`: set `expires_at` ke masa lalu lalu tekan `pc` → tidak ada transaksi, answer berisi `"kedaluwarsa"`.
  - `callback_data_within_64_bytes`: encode setiap varian `Callback` dengan nilai `i64::MAX` → `len() <= 64`. Semua `data` di keyboard yang terekam selama test ini juga ≤ 64.
- [ ] **Step 2:** Jalankan `cargo test --test bot_prompts`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan quality gate backend (`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`). Expected: semua PASS.
- [ ] **Step 5:** Commit: `git commit -am "bot: category prompt and keyword learning"`

---

### Task 15: Bot: perintah saldo, ringkasan, undo, hapus, edit, grup

**Files:**
- Create: `backend/src/telegram/queries.rs`
- Modify: `backend/src/telegram/handler.rs`
- Test: `backend/tests/bot_commands.rs`

**Interfaces:**
- Consumes: `wallets::list`, `reports::{totals, by_category}`, `period::{range, today_in}`, `transactions::{latest_by_user, get_by_short_id, delete, update}`, `parser::extract_amount`, `groups::list_for_user`, `users::set_active_group`.
- Produces (teks balasan, semua untuk grup aktif user):
  - `/saldo` → `"💼 Saldo {nama grup}\n• {kantong}: {Rp}\n…\nTotal: {Rp}"`
  - `/hari` `/minggu` `/bulan` → `"📊 {Hari ini|Minggu ini|Bulan ini} ({dd MMM}–{dd MMM})\nPemasukan: {Rp}\nPengeluaran: {Rp}\nSelisih: {Rp}\nTerbesar:\n1. {kategori} {Rp}\n2. …"` (maksimal 3 kategori pengeluaran; kalau tidak ada data, bagian "Terbesar" dihilangkan). Rentang dari `period::range` dengan `period_start_day` user.
  - `/undo` → hapus `latest_by_user` lalu balas `"↩️ Dibatalkan: {tx_line}"`. Kalau tidak ada → `"Belum ada transaksi untuk dibatalkan."`
  - `/hapus <id>` → id tanpa `#`, case-insensitive. Balas `"🗑 Dihapus: {tx_line}"` atau `"Transaksi #{id} tidak ditemukan."`
  - `/edit <id> <arg>` → kalau `extract_amount(arg)` menghasilkan nominal dan sisa teksnya kosong, ubah amount; selain itu ubah note. Balas `"✏️ Diubah: {tx_line}"`.
  - `/grup` → `"Grup aktif: {nama}\nPilih grup:"` dengan satu tombol per grup (`g:{id}`; grup aktif diberi awalan `✅ `). Callback `g` → `set_active_group` lalu edit pesan menjadi `"Grup aktif sekarang: {nama}"`.

- [ ] **Step 1:** Tulis test `saldo_lists_wallets`, `bulan_summary_with_top_categories` (pakai `set_now`), `undo_deletes_latest_own_tx` (transaksi user lain di grup yang sama tidak terhapus), `hapus_unknown_id`, `edit_amount_vs_note` (`/edit {id} 30rb` mengubah amount, `/edit {id} kopi susu` mengubah note), dan `grup_switch_changes_where_next_tx_goes`.
- [ ] **Step 2:** Jalankan `cargo test --test bot_commands`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan quality gate backend (`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`). Expected: semua PASS.
- [ ] **Step 5:** Commit: `git commit -am "bot: saldo, summaries, undo, hapus, edit, grup"`

---

### Task 16: Scaffold frontend, klien API, sesi, login, layout

**Files:**
- Create: `frontend/` (Vite vue-ts) dengan `eslint.config.js`, `.prettierrc`, dan script npm `lint`, `typecheck`, `test`; `src/app/{main.ts,App.vue,router.ts}`, `src/styles/main.css` (token Design System), `src/shared/api/{client.ts,types.ts}`, `src/shared/lib/{format.ts,period.ts}`, semua primitive `src/shared/ui/*` (lihat Design System), `src/layouts/*`, `src/features/auth/{store.ts,api.ts,components/TelegramLoginButton.vue,pages/LoginPage.vue,pages/MagicPage.vue}`, `src/features/groups/{api.ts,components/GroupSwitcher.vue}`, kerangka `api.ts` untuk tiap fitur
- Test: `tests/shared/{format.test.ts,period.test.ts,client.test.ts}`, `tests/shared/ui/Modal.test.ts`

**Interfaces:**
- Consumes: Kontrak API.
- Produces:
  - `shared/api/types.ts`: tipe TS untuk semua bentuk JSON di Kontrak API (nama sama persis: `Me`, `GroupSummary`, `Member`, `Invite`, `InvitePreview`, `Wallet`, `Category`, `Tx`, `TxPage`, `CategoryTotal`, `Overview`, `Summary`).
  - `shared/api/client.ts`: `class ApiError extends Error { status: number; code: string }` dan `api<T>(method: string, path: string, body?: unknown): Promise<T>` (prefix `/api`, `credentials: 'include'`, JSON). Status 401 memanggil callback `onUnauthorized` yang didaftarkan lewat `setUnauthorizedHandler(fn)`.
  - `shared/lib/format.ts`: `formatRupiah(n: number): string` (output sama dengan Rust), `formatDate(iso: string): string` (`"24 Des 2026"`), `parseRupiahInput(s: string): number | null` (`"25.000"` → 25000).
  - `shared/lib/period.ts`: `type Period = 'day'|'week'|'month'|'year'` dan `periodRange(p: Period, today: Date, startDay: number): { from: string; to: string }`, port dari Task 4 dengan kasus uji yang sama.
  - `features/auth/store.ts` (pinia `useSessionStore`): state `me: Me | null`. Actions `load()`, `loginTelegram(payload)`, `loginMagic(token)`, `devLogin(id, name)`, `logout()`, `switchGroup(id)`. Getter `activeGroup`.
  - `features/*/api.ts`: composable vue-query dengan key `[resource, gid, params]`: `useWallets(gid)`, `useCategories(gid)`, `useTransactions(gid, filter)` (infinite), `useOverview(gid, range)`, `useSummary(gid, range)`, `useGroups()`, `useMembers(gid)`, `useInvites(gid)`, plus mutation per resource. Setiap mutation meng-invalidate key resource-nya, dan mutation transaksi juga meng-invalidate `overview`, `summary`, dan `wallets`.
  - Router:
    - `/login`, `/auth/magic`, `/undangan/:token` (publik)
    - `/dashboard` (layout) dengan child `''` Overview, `transactions`, `wallets`, `categories`, `summary`, `groups`, `settings`
    - guard: rute di bawah `/dashboard` memanggil `session.load()`; kalau 401 → `/login?redirect=…`
  - `LoginPage`: muat `GET /api/config`, sisipkan script `https://telegram.org/js/telegram-widget.js?22` dengan `data-telegram-login={bot_username}`, `data-size="large"`, `data-onauth="onTelegramAuth(user)"` (fungsi global memanggil `loginTelegram`), dan teks "Atau ketik /dashboard di bot Telegram untuk link login". Kalau `dev_login` aktif, tampilkan form Telegram ID + nama.
  - `MagicPage`: baca `?token`, panggil `loginMagic`, lalu arahkan ke `/dashboard` (atau tampilkan pesan error dan link ke `/login`).
  - `DashboardLayout` = `AppBackground` + `SidebarRail` + `TopBar` + `BottomNav` sesuai bagian **Layout responsif** di Design System. Tombol "Catat via Telegram" membuka `https://t.me/{bot_username}`. FAB **+** di mobile membuka `TxFormModal` (dibuat di Task 18; sampai saat itu arahkan ke `/dashboard/transactions?new=1`).
  - `LoginPage`: kartu kaca di tengah layar dengan logo, judul "Masuk ke CashTracker", dan `TelegramLoginButton`.
  - Vite dev proxy `/api` → `http://localhost:8080`.

- [ ] **Step 1:** Scaffold `npm create vite@latest frontend -- --template vue-ts`, pasang dependensi (lihat Tech Stack), lalu set Tailwind v4 lewat `@tailwindcss/vite`. Tulis test:
  - `format.test.ts`: `formatRupiah(18000) === 'Rp18.000'`, `formatRupiah(0) === 'Rp0'`, `formatRupiah(-5000) === '-Rp5.000'`, `parseRupiahInput('25.000') === 25000`, `parseRupiahInput('abc') === null`.
  - `period.test.ts`: enam kasus `range` dari Task 4, dengan nilai yang sama.
  - `Modal.test.ts`: Esc meng-emit `close`; fokus berpindah ke elemen pertama di dalam modal saat dibuka.
  - `client.test.ts`: mock `fetch` mengembalikan 401 → handler terpanggil dan `ApiError.status === 401`; 422 `{error:'validation', message:'X'}` → `ApiError.message === 'X'`.
- [ ] **Step 2:** Jalankan `cd frontend && npm run test`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan semua file di atas.
- [ ] **Step 4:** Jalankan `npm run lint && npm run typecheck && npm run test`. Expected: semua PASS. Lalu verifikasi manual: jalankan backend (`DEV_LOGIN=true`) + `npm run dev`, dev-login → masuk `/dashboard` → layout tampil benar di lebar 375, 768, dan 1280 px (rail vs bottom nav) → ganti grup lewat switcher → reload tetap login.
- [ ] **Step 5:** Commit: `git add frontend && git commit -m "frontend scaffold, api client, auth, layout"`

---

### Task 17: Halaman Overview dan Summary

**Files:**
- Create: `src/features/reports/{api.ts,components/PeriodPicker.vue,components/TrendChart.vue,components/CategoryDonut.vue,pages/OverviewPage.vue,pages/SummaryPage.vue}`, `src/features/transactions/components/TxList.vue`
- Test: `tests/features/transactions/TxList.test.ts`

**Interfaces:**
- Consumes: `useOverview`, `useSummary`, `periodRange`, `formatRupiah`.
- Produces:
  - `TxList.vue` props `{ items: Tx[]; compact?: boolean }`, emit `edit(tx)` dan `delete(tx)`. Item dikelompokkan per `occurred_on`, setiap baris menampilkan ikon kategori, catatan, kantong, nama pembuat (kalau grup bukan personal), dan nominal berwarna (income hijau `+`, expense merah `−`). Dipakai lagi di Task 18.
  - `PeriodPicker.vue` `v-model: { period: Period; anchor: string }` dengan tombol Hari/Minggu/Bulan/Tahun dan navigasi ‹ › untuk geser periode.
  - Overview:
    - komposisi sesuai **Komposisi Overview** di Design System;
    - `StatCard` Pemasukan, Pengeluaran, Selisih, Jumlah transaksi untuk bulan berjalan sesuai `period_start_day`;
    - `TrendChart` pengeluaran harian 30 hari dari `GET …/reports/daily?kind=expense&from&to`;
    - "Transaksi Terbaru" (`TxList compact`, link "Lihat semua");
    - "Saldo per Kantong" + total;
    - kalau belum ada transaksi, tampilkan `EmptyState` "Belum ada transaksi. Coba ketik `kopi 18rb` di bot Telegram".
  - Summary: `PeriodPicker`, 3 `StatCard`, donut "Pengeluaran per Kategori" (`CategoryDonut`, Chart.js doughnut, warna dari `category.color`), bar horizontal "Sumber Pemasukan", dan `EmptyState` "Belum ada data pengeluaran."

- [ ] **Step 1:** Tulis `tests/features/transactions/TxList.test.ts`: render 3 transaksi di 2 tanggal → muncul 2 header tanggal, nominal income diawali `+`, expense diawali `−`.
- [ ] **Step 2:** Jalankan `npm run test -- TxList`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan komponen dan kedua halaman.
- [ ] **Step 4:** Jalankan `npm run lint && npm run typecheck && npm run test`. Expected: PASS. Verifikasi manual: catat 3 transaksi lewat bot (mode polling) → angka Overview cocok dengan `/bulan` di bot, dan donut Summary menampilkan kategori yang benar.
- [ ] **Step 5:** Commit: `git commit -am "frontend: overview and summary pages"`

---

### Task 18: Halaman Transaksi

**Files:**
- Create: `src/features/transactions/{pages/TransactionsPage.vue,components/TxFormModal.vue}`
- Modify: `src/layouts/BottomNav.vue` (FAB membuka `TxFormModal`)
- Test: `tests/features/transactions/TxFormModal.test.ts`

**Interfaces:**
- Consumes: `useTransactions` (infinite), mutation create/update/delete transaksi, `useCategories`, `useWallets`, `useMembers`, `TxList`, `ConfirmDialog`.
- Produces:
  - `TxFormModal.vue` props `{ open: boolean; initial?: Tx; categories: Category[]; wallets: Wallet[] }`, emit `submit(payload: { kind; amount; category_id: number|null; wallet_id; note; occurred_on })` dan `close`. Isinya: toggle Pengeluaran/Pemasukan (mengganti daftar kategori sesuai kind dan mereset kategori kalau kind-nya berbeda), input jumlah (`parseRupiahInput`), kategori, kantong (default = kantong utama), tanggal (default hari ini), dan catatan. Validasi: jumlah > 0 → `"Jumlah harus lebih dari 0."`
  - Halaman:
    - judul "Transaksi" dan subjudul "Riwayat semua pemasukan dan pengeluaran.";
    - kotak cari (debounce 300 ms);
    - filter: tipe, kategori, kantong, anggota (hanya grup non-personal), rentang tanggal, dan "Hapus semua filter";
    - tombol "Tambah Transaksi";
    - infinite scroll dengan tombol "Muat lebih banyak" sebagai fallback;
    - edit lewat modal yang sama;
    - hapus lewat `ConfirmDialog` ("Transaksi ini akan dihapus permanen. Lanjutkan?");
    - filter disinkronkan ke query string URL.

- [ ] **Step 1:** Tulis test:
  - `TxFormModal`: submit dengan jumlah kosong → pesan error tampil dan `submit` tidak di-emit.
  - Pindah ke Pemasukan → opsi kategori hanya yang income.
  - Input valid → `submit` di-emit dengan `amount: 25000`.
- [ ] **Step 2:** Jalankan `npm run test -- TxFormModal`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `npm run lint && npm run typecheck && npm run test`. Expected: PASS. Verifikasi manual: tambah, edit, dan hapus transaksi; filter + cari bekerja; reload mempertahankan filter dari URL; saldo di Overview ikut berubah.
- [ ] **Step 5:** Commit: `git commit -am "frontend: transactions page"`

---

### Task 19: Halaman Kantong dan Kategori

**Files:**
- Create: `src/features/wallets/pages/WalletsPage.vue`, `src/features/categories/pages/CategoriesPage.vue`
- Test: `tests/features/categories/CategoriesPage.test.ts`

**Interfaces:**
- Consumes: query/mutation wallets dan categories, `Modal`, `ConfirmDialog`, `ApiError`.
- Produces:
  - **Kantong:**
    - kartu "Total saldo" dan daftar kantong (ikon per kind, badge "Utama", saldo);
    - modal Tambah/Ubah dengan field Nama (placeholder "Contoh: BCA, GoPay, Tunai"), Tipe, Saldo Awal (hint "Saldo sebelum transaksi tercatat."), Alias untuk bot (dipisah koma, hint "Kata yang kamu ketik di chat, mis. bca, m-banking"), dan checkbox "Jadikan kantong utama";
    - hapus dengan konfirmasi "Transaksi di kantong ini akan dipindahkan ke kantong utama. Lanjutkan?";
    - tombol hapus disembunyikan untuk kantong utama.
  - **Kategori:**
    - dua bagian, Pengeluaran dan Pemasukan, dengan kartu per kategori (ikon, nama, chip keyword);
    - chip keyword bisa dihapus (×) dan ditambah lewat input inline "Tambah keyword…" (Enter → PATCH);
    - modal Tambah/Ubah dengan field Nama, Jenis, Ikon (input emoji), Warna (`<input type=color>`), dan Kata Kunci (dipisah koma);
    - error 422 dari server (mis. keyword duplikat) tampil di bawah field / sebagai toast;
    - hapus dengan konfirmasi "Kategori ini akan dihapus. Transaksinya menjadi Tanpa kategori. Lanjutkan?".

- [ ] **Step 1:** Tulis `tests/features/categories/CategoriesPage.test.ts`: mock mutation menolak dengan `ApiError(422,'validation','Keyword "kopi" sudah digunakan di kategori "Makanan & Minuman".')` → pesan itu tampil.
- [ ] **Step 2:** Jalankan `npm run test -- CategoriesPage`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `npm run lint && npm run typecheck && npm run test`. Expected: PASS. Verifikasi manual: tambah alias `bca` ke kantong BCA, lalu ketik di bot `makan 30rb bca` → tercatat di BCA. Tambah keyword `arisan` lewat dashboard → bot langsung mengenalinya.
- [ ] **Step 5:** Commit: `git commit -am "frontend: wallets and categories pages"`

---

### Task 20: Halaman Grup, Undangan, Pengaturan

**Files:**
- Create: `src/features/groups/pages/{GroupsPage.vue,InvitePage.vue}`, `src/features/settings/pages/SettingsPage.vue`
- Test: `tests/features/groups/InvitePage.test.ts`

**Interfaces:**
- Consumes: `useGroups`, `useMembers`, `useInvites` + mutation, `session.switchGroup`, `PATCH /me`.
- Produces:
  - **GroupsPage:**
    - daftar grup (badge Personal/Owner/Member, jumlah anggota, tombol "Pindah ke grup ini");
    - tombol "Buat Grup" (modal Nama Grup, maksimal 100 karakter);
    - detail grup terpilih:
      - Rename (owner);
      - daftar anggota dengan tombol "Keluarkan" (owner, bukan dirinya) dan tombol "Keluar dari grup" (member);
      - bagian "Link Undangan" (owner, non-personal):
        - input "Untuk siapa? (opsional)" dan tombol "Buat link baru";
        - daftar link aktif (label, "Berlaku sampai …") dengan tombol Salin, Bagikan ke Telegram (`https://t.me/share/url?url={url}&text=…`), dan Cabut;
        - catatan "Kirim link ini ke orang yang diundang, jangan dibuka sendiri: siapa pun yang memakainya lebih dulu menjadi anggota."
  - **InvitePage** (`/undangan/:token`, publik):
    - tampilkan `InvitePreview` ("{inviter} mengundangmu ke grup {group}");
    - kalau belum login, tampilkan `TelegramLoginButton` (dari Task 16);
    - kalau sudah login, tombol "Gabung" → accept → redirect ke `/dashboard`;
    - status selain `valid` → pesan "Link undangan sudah tidak berlaku." + link ke beranda.
  - **SettingsPage:**
    - Profil (Nama Tampilan, maksimal 64 karakter);
    - Zona Waktu (select berisi `Asia/Jakarta`, `Asia/Makassar`, `Asia/Jayapura`, + opsi lain lewat input);
    - "Tanggal awal periode bulanan" (1–28, hint "Isi dengan tanggal gajian kalau mau laporan bulanan mengikuti gajian");
    - "Akun Terhubung" (Telegram @username, read-only);
    - tombol Keluar.

- [ ] **Step 1:** Tulis `tests/features/groups/InvitePage.test.ts`: preview `status: 'used'` → menampilkan "Link undangan sudah tidak berlaku." dan tidak ada tombol Gabung. Preview `valid` + sudah login → tombol "Gabung" ada.
- [ ] **Step 2:** Jalankan `npm run test -- InvitePage`. Expected: FAIL.
- [ ] **Step 3:** Implementasikan.
- [ ] **Step 4:** Jalankan `npm run lint && npm run typecheck && npm run test`. Expected: PASS. Verifikasi manual dengan dua akun dev-login: A membuat grup "Keluarga" + link → B membuka link di jendela incognito, login, lalu Gabung → B melihat grup Keluarga sebagai grup aktif. B mencatat lewat dashboard → A melihat transaksi itu dengan "Oleh: B". Ubah `period_start_day` ke 25 → rentang Overview berubah.
- [ ] **Step 5:** Commit: `git commit -am "frontend: groups, invites, settings"`

---

### Task 21: Deploy Podman di VPS

**Files:**
- Create: `backend/Containerfile`, `frontend/Containerfile`, `compose.yaml`, `Caddyfile`, `scripts/set-webhook.sh`, `README.md`
- Modify: `.env.example`

**Interfaces:**
- Produces:
  - `backend/Containerfile`: multi-stage. Builder `rust:1-bookworm` menjalankan `cargo build --release` dengan `SQLX_OFFLINE=true`, jadi `cargo sqlx prepare` harus dijalankan dan `.sqlx/` di-commit. Runtime `debian:bookworm-slim` + `ca-certificates`, user non-root, `EXPOSE 8080`.
  - `frontend/Containerfile`: builder `node:22` menjalankan `npm ci && npm run build`. Runtime `caddy:2` dengan `/srv` berisi `dist`.
  - `compose.yaml` (format Compose Spec, dijalankan dengan `podman compose`; image ditulis lengkap `docker.io/library/...` karena Podman tidak punya registry default):
    - `db` (postgres:16, volume, healthcheck `pg_isready`, tanpa port publik);
    - `backend` (env dari `.env`, `depends_on db healthy`, `TELEGRAM_MODE=webhook`);
    - `web` (image frontend/caddy, port 80/443, volume `caddy_data`).
  - `Caddyfile`:
    ```
    {$DOMAIN} {
      encode gzip
      handle /api/* { reverse_proxy backend:8080 }
      handle /telegram/* { reverse_proxy backend:8080 }
      handle /healthz { reverse_proxy backend:8080 }
      handle { root * /srv; try_files {path} /index.html; file_server }
    }
    ```
  - `scripts/set-webhook.sh`: membaca `.env` lalu menjalankan `curl -s "https://api.telegram.org/bot$BOT_TOKEN/setWebhook" -d url="$PUBLIC_URL/telegram/webhook" -d secret_token="$WEBHOOK_SECRET" -d 'allowed_updates=["message","callback_query"]'`.
  - `README.md` berisi:
    - Dev: `podman machine start` (macOS), `./scripts/dev-db.sh`, `cp .env.example .env`, `cd backend && cargo run`, `cd frontend && npm run dev`, membuat bot di @BotFather, dan `/setdomain` untuk Login Widget (hanya untuk domain produksi; di lokal pakai dev-login atau `/dashboard` di bot).
    - Prod: isi `.env` (`DOMAIN`, `PUBLIC_URL=https://DOMAIN`, `COOKIE_SECURE=true`, `DEV_LOGIN=false`, `WEBHOOK_SECRET` acak), install `podman` + `podman-compose` di VPS, `podman compose up -d --build`, `./scripts/set-webhook.sh`, lalu buat unit systemd (`podman generate systemd` atau Quadlet) agar container hidup lagi setelah reboot.
    - Backup: cron harian `podman compose exec -T db pg_dump -U cashtracker cashtracker | gzip > backups/$(date +%F).sql.gz`.

- [ ] **Step 1:** Jalankan `cd backend && cargo sqlx prepare` untuk menghasilkan `.sqlx/`, lalu tulis kedua Containerfile, `compose.yaml`, Caddyfile, skrip, dan README. Tambahkan juga `.github/workflows/ci.yml` (job backend: service postgres:16 + quality gate backend; job frontend: quality gate frontend).
- [ ] **Step 2:** Verifikasi lokal dengan `DOMAIN=localhost podman compose up -d --build` (butuh `brew install podman-compose` atau `docker-compose` sebagai provider), lalu `curl -k https://localhost/healthz`. Expected: `ok`. `curl -k https://localhost/dashboard` mengembalikan HTML SPA. `curl -k https://localhost/api/me` mengembalikan 401 JSON.
- [ ] **Step 3:** Verifikasi `curl -k -X POST https://localhost/telegram/webhook -H 'content-type: application/json' -d '{}'`. Expected: 401 (tanpa secret).
- [ ] **Step 4:** Jalankan seluruh quality gate sekali lagi (backend + frontend, lihat Global Constraints). Expected: semua PASS.
- [ ] **Step 5:** Commit: `git add -A && git commit -m "podman deployment and CI"`

---

## Cakupan PRD (MVP) → Task

| Requirement PRD | Task |
|---|---|
| AUTH-1, AUTH-4 | 6, 16 |
| AUTH-2 (`/start` + magic link) | 6, 13 |
| AUTH-5 | 13 |
| GR-1 | 5 |
| GR-2, GR-3, GR-6 | 11, 20 |
| GR-4 | 6 (API), 15 (`/grup`), 16 (switcher) |
| CHAT-1, CHAT-2, CHAT-4, CHAT-5 | 2, 3, 13 |
| CHAT-3 | 14 |
| CHAT-8, CHAT-9 | 13, 15 (`/budget` ditunda ke Fase 2 karena modul budget belum ada) |
| OV-1, OV-2, OV-3, OV-6 | 10, 16, 17 |
| TX-1 s/d TX-4 | 9, 18 |
| WL-1 s/d WL-4 | 7, 19 |
| CT-1 s/d CT-3 | 5, 8, 19 |
| SM-1, SM-2 | 4, 10, 17 |
| ST-1, ST-2 | 6, 20 |
| Deploy VPS (Podman) | 21 |
