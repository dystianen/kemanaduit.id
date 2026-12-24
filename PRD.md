# PRD — Kemanaduit (dulu Northstar) (Personal Cash Tracker: Dashboard + Bot Telegram & WhatsApp)

> Nama produk: **Kemanaduit** (kemanaduit.id) · Bot: `@northstar_money_bot`
> Versi: 1.1 · Tanggal: 24 Des 2026 · Referensi: cashtracker.id (dashboard)
> Scope: **Dashboard web + bot chat**. Landing page **tidak** termasuk.

---

## Bagian A — Analisis Fitur cashtracker.id

Dashboard cashtracker.id ada di balik login, jadi analisis ini diambil dari bundle JS publik (route, teks UI, endpoint API) dan endpoint `GET api.cashtracker.id/subscription/plans`. Saya tidak login ke dalam dashboard-nya.

### A.1 Arsitektur yang terlihat
| Aspek | Temuan |
|---|---|
| Frontend | React SPA (Vite), PWA (install ke homescreen, `sw.js`, push notification), tema light/dark + tema tambahan yang terbuka lewat level gamifikasi, bahasa ID/EN |
| Backend | REST API di `api.cashtracker.id` + **Socket.IO** untuk chat realtime di dashboard |
| Login | Telegram, WhatsApp, atau Google OAuth. Satu akun bisa terhubung ke banyak kanal |
| AI ("Cashper") | Parsing bahasa natural → transaksi, OCR struk (JPG/PNG/WebP/HEIC/PDF, maks. 10 MB), voice note (maks. 15 detik, transkripsi Bahasa Indonesia), Q&A keuangan, insight dengan feedback 👍/👎 |
| Mode penyimpanan grup | **Smart Mode** (server, default), **Sheets Mode** (ke Google Sheets), **Duo Mode** (keduanya). Sheets masih "sedang disiapkan" |

### A.2 Menu dashboard (sidebar)
| Menu | Route | Fungsi |
|---|---|---|
| **Overview** | `/dashboard` | Sapaan, kartu Pemasukan / Pengeluaran / Selisih bulan ini, 5 transaksi terbaru, status budget (bar merah kalau ≥90%), saldo per kantong, banner "Sambungkan Telegram" |
| **Chat** | `/dashboard/chat` | Chat in-app dengan AI. Bisa ketik ("nasi padang 20rb", "gaji 5jt"), lampirkan foto struk / kamera, rekam suara. Status koneksi socket, riwayat dengan scroll ke atas, hapus pesan terpilih atau semua, batas harian, maks. 2000 karakter |
| **Transaksi** | `/dashboard/transactions` | Tabel riwayat. Cari (kategori/catatan), filter (tipe, kategori, pengguna, kantong, rentang tanggal, jumlah data), edit inline (kategori, kantong, tanggal), multi-select + hapus massal, **Ekspor** (CSV/XLSX/PDF, maks. 10.000 baris) & **Impor** |
| **Kantong** (Wallets) | `/dashboard/wallets` | Dompet/rekening: tipe Tunai / Bank / E-Wallet / Lainnya, saldo awal, kantong utama (default). Total saldo + saldo per kantong. Kalau kantong dihapus, transaksinya pindah ke kantong utama |
| **Saldo Bersama** | `/dashboard/shared` | Hutang-piutang ala Splitwise: tambah pengeluaran bersama, dibayar oleh siapa, dibagi dengan siapa (bagi rata), saldo bersih, "Selesaikan" (catat pelunasan), aktivitas terbaru |
| **Summary** | `/dashboard/summary` | Ringkasan per periode (harian/mingguan/bulanan/tahunan): pengeluaran per kategori (chart), sumber pemasukan |
| **Budget** | `/dashboard/budgets` | Batas pengeluaran per kategori per periode, progres "terpakai X dari Y" |
| **Kategori** | `/dashboard/categories` | Kategori sistem + buatan sendiri. Tiap kategori punya **kata kunci** (mis. "gym, lari, renang") untuk auto-kategorisasi. Import kategori default, hapus massal, batas jumlah keyword per kategori |
| **Recurring** | `/dashboard/recurring` | Transaksi otomatis berulang (nama, jumlah, kategori, frekuensi, tanggal mulai, "Berikutnya: …") |
| **Grup** | `/dashboard/groups` | Ruang data terpisah (Personal, Keluarga, Usaha). Switch grup aktif, kode undangan, link undangan sekali pakai (24 jam), anggota (owner/admin/member), notifikasi push saat anggota mencatat, pilih template kategori |
| **Pencapaian** | `/dashboard/achievements` | Gamifikasi: level, XP (dengan batas harian), streak harian, badge, misi berulang, "Misi Premium" yang menghadiahkan hari premium |
| **Pengaturan** | `/dashboard/settings` | Profil (nama tampilan), kanal terhubung (Telegram/WA/Google: hubungkan atau putus, minimal 1 kanal), sinkron status WA, install PWA, push notification, **format balasan chat** (tampilkan ID transaksi `[#a4f9c]` / tanggal), tema, ulangi tutorial onboarding |
| Langganan / Pricing / Cashfiliate | `/subscription`, `/pricing`, `/cashfiliate` | Monetisasi: paket, invoice, voucher, referral |

### A.3 Integrasi Telegram & WhatsApp
- **Menghubungkan akun:** di Pengaturan, user mengisi Telegram ID atau nomor WA, lalu sistem membuat **kode verifikasi (berlaku 10 menit)**. Tombol "Buka Telegram/WhatsApp" membuka bot dengan kode sudah terisi (deep link). User mengirim kode, lalu klik **Verifikasi**.
- **Mencatat:** pesan bahasa natural ("Makan siang 25 ribu", "jual lemari 1,5jt"), bisa beberapa transaksi dalam satu pesan, plus foto struk.
- **Balasan bot:** `✅ Dicatat: …` berisi kategori, nominal, kantong (💼), dan opsional ID pendek untuk mengedit. Ada juga info transfer antar kantong (`Rp… (A → B) + biaya Rp…`).
- **Perintah/AI:** `/summary` (ringkasan + insight), tanya "boleh beli sepatu 300k?" (analisis dampak ke saldo), minta file ekspor lewat chat (khusus Business).
- **Proaktif:** peringatan saldo menipis (*days-left-to-zero*), alert setelah transaksi besar, ringkasan mingguan.
- **WhatsApp:** khusus Premium. Akun gratis dibatasi kuota pesan per hari atau minggu. Ada verifikasi bahwa user sudah menyimpan nomor bot (dipakai untuk *dashboard linking* dari WA).

### A.4 Paket (dari API, harga IDR/bulan)
| Paket | Normal → Launch | Inti |
|---|---|---|
| Freemium | 0 | Transaksi tak terbatas, 1 grup, insight dasar, kategori keyword |
| Personal | 29rb → 19rb | + Recurring, 2 grup, AI prioritas, insight penuh |
| Family | 59rb → 39rb | + 5 grup, multi-member |
| Business | 149rb → 99rb | + 10 grup, export/import Excel/CSV/PDF, ekspor lewat chat |

### A.5 Penilaian untuk kebutuhan pribadi
| Fitur | Ambil? | Alasan |
|---|---|---|
| Catat lewat chat (Telegram/WA/in-app) + AI parsing | ✅ Inti | Ini nilai utama produknya |
| Scan struk & voice note | ✅ | Sangat membantu input cepat |
| Overview, Transaksi, Kantong, Kategori+keyword, Budget, Summary, Recurring | ✅ | Fondasi pencatatan |
| Insight AI, alert saldo, "boleh beli?" | ✅ (fase 2) | Bernilai tinggi, butuh data dulu |
| Saldo Bersama (hutang-piutang) | ✅ (fase 2) | Berguna, tapi versi sederhana (tanpa akun teman) |
| Ekspor CSV/XLSX | ✅ | Backup data milik sendiri |
| Grup multi-member, undangan | ✅ | Dipakai bersama pasangan/keluarga (tanpa sistem kursi/kuota) |
| Gamifikasi (XP, streak, badge) | ⚠️ Minimal | Cukup streak harian untuk menjaga kebiasaan |
| Langganan, pricing, voucher, Cashfiliate, admin, kuota | ❌ | Tidak relevan untuk pemakaian pribadi |

---

## Bagian B — PRD

### 0. Keputusan yang Sudah Diambil
| # | Topik | Keputusan |
|---|---|---|
| 1 | Kanal chat | **Telegram saja** dulu. WhatsApp ditunda (backlog) |
| 2 | Pengguna | **Multi-user + grup bersama** sejak awal (Personal + grup Keluarga/Usaha) |
| 3 | AI | **Belum wajib.** Parser berbasis aturan (regex + keyword). Gemini (free tier) jadi lapisan **opsional** yang bisa dinyalakan lewat config |
| 4 | Stack | Frontend **Vue 3**, backend **Rust** |
| 5 | Struk | **1 struk = 1 transaksi** (total), item disimpan sebagai catatan |
| 6 | Hosting | **VPS + Podman** (app + PostgreSQL 16 + caddy) |
| 7 | Hak edit di grup | Semua anggota boleh edit/hapus semua transaksi grup (dicatat `updated_by` untuk jejak) |

### 1. Ringkasan
Aplikasi pencatat keuangan multi-user. Input utamanya lewat **bot Telegram** dengan bahasa natural sederhana ("kopi 18rb"). Dashboard web (Vue, PWA) dipakai untuk melihat, merapikan, menganalisis, dan mengatur data. Data bisa dimiliki pribadi atau dibagi dalam **grup** (misalnya keluarga).

### 2. Masalah & Tujuan
**Masalah:** aplikasi keuangan biasa meminta user membuka aplikasi dan mengisi form, sehingga kebiasaan mencatat sering berhenti.

**Tujuan:**
1. Mencatat satu transaksi butuh < 5 detik dari Telegram.
2. Selalu tahu: uang habis ke mana, saldo tiap kantong, dan apakah budget aman, baik pribadi maupun keluarga.
3. Data milik sendiri, self-hosted, dan bisa diekspor.

**Metrik sukses:**
- ≥ 90% transaksi tercatat di hari yang sama.
- Parser aturan benar (jumlah + kategori) ≥ 80% tanpa AI, ≥ 90% dengan Gemini aktif.
- Balasan bot < 1 detik untuk teks (tanpa AI) dan < 3 detik dengan AI.

### 3. Pengguna & Peran
| Peran | Hak |
|---|---|
| **User** | Punya akun, otomatis punya grup **Personal** (pribadi, tidak bisa diundang) |
| **Owner grup** | Membuat grup bersama, mengundang/mengeluarkan anggota, rename/hapus grup, mengelola kantong/kategori/budget grup |
| **Member grup** | Mencatat, melihat, mengedit & menghapus **semua** transaksi grup (untuk sekarang; dibuat bisa diatur nanti lewat setting grup) |

Setiap user punya **grup aktif**. Semua input dari Telegram dan tampilan dashboard mengikuti grup aktif tersebut.

### 4. Ruang Lingkup
**Termasuk:** dashboard web (Vue PWA), bot Telegram, parser aturan, grup multi-user, laporan, budget, recurring, ekspor, integrasi Gemini opsional.
**Tidak termasuk (sekarang):** WhatsApp, landing page, langganan/pembayaran, referral, panel admin, kuota paket, aplikasi native.

### 5. Kebutuhan Fungsional

#### 5.1 Autentikasi & Akun
| ID | Kebutuhan | Prioritas |
|---|---|---|
| AUTH-1 | **Login dengan Telegram** (Telegram Login Widget, verifikasi hash HMAC dengan bot token). Akun otomatis dibuat dan Telegram otomatis terhubung | P0 |
| AUTH-2 | Daftar dari bot: `/start` di bot yang belum dikenal membuat akun + grup Personal dan mengirim tombol "Buka Dashboard" (magic link sekali pakai, TTL 10 menit) | P0 |
| AUTH-3 | Login Google OAuth (opsional). Menghubungkan Telegram ke akun Google: dashboard membuat kode (TTL 10 menit), lalu deep link `t.me/<bot>?start=link_<kode>` | P2 |
| AUTH-4 | Session: cookie httpOnly + session di DB (atau JWT pendek + refresh token) | P0 |
| AUTH-5 | Chat dari Telegram ID yang belum punya akun hanya bisa `/start` | P0 |

#### 5.2 Grup (multi-user)
| ID | Kebutuhan | Prioritas |
|---|---|---|
| GR-1 | Grup **Personal** otomatis per user | P0 |
| GR-2 | Buat grup bersama (nama, ikon). Pembuat menjadi owner | P0 |
| GR-3 | Undang lewat **link undangan** (token sekali pakai, berlaku 24 jam, bisa dicabut) atau **kode undangan**. Penerima login dengan Telegram lalu bergabung | P0 |
| GR-4 | Pindah grup aktif dari sidebar dashboard dan dari bot (`/grup` → inline keyboard daftar grup) | P0 |
| GR-5 | Catat ke grup tertentu tanpa pindah grup: prefix `#keluarga kopi 18rb` | P1 |
| GR-6 | Daftar anggota, keluarkan anggota (owner), keluar dari grup (member) | P0 |
| GR-7 | Notifikasi Telegram ke anggota lain saat ada transaksi baru di grup (bisa dimatikan per user) | P1 |
| GR-8 | Hapus grup (owner, dengan konfirmasi; data ikut terhapus) | P1 |
| GR-9 | Saat membuat grup, kategori bisa disalin dari template default atau dari grup Personal | P2 |

#### 5.3 Pencatatan via Telegram
**Parser aturan (tanpa AI), wajib:**
| ID | Kebutuhan | Prioritas |
|---|---|---|
| CHAT-1 | Ekstraksi nominal: `25rb`, `25 ribu`, `25k`, `1,5jt`, `1.5 juta`, `Rp25.000`, `25000`. Teks sisanya menjadi **catatan** | P0 |
| CHAT-2 | Tipe: default **pengeluaran**. Menjadi **pemasukan** kalau ada keyword dari kategori pemasukan (gaji, jual, bonus, transfer masuk, dll.) atau prefix `+` (`+5jt gaji`) | P0 |
| CHAT-3 | Kategori dari **keyword match** (kata/frasa terpanjang menang). Kalau tidak ada yang cocok, bot bertanya dengan inline keyboard berisi kategori yang sering dipakai, dan pilihan user bisa langsung disimpan sebagai keyword baru ("Ingat 'xxx' → Makanan?") | P0 |
| CHAT-4 | Kantong dari keyword nama kantong/alias (`gopay`, `bca`, `cash`). Kalau tidak disebut, pakai kantong utama | P0 |
| CHAT-5 | Banyak transaksi dalam satu pesan, dipisah baris baru atau koma | P0 |
| CHAT-6 | Tanggal: `kemarin`, `2 hari lalu`, `tgl 20`, `20/12` | P1 |
| CHAT-7 | Transfer antar kantong: `tf bca gopay 100rb` (+ `biaya 2500`) | P1 |
| CHAT-8 | Balasan: `✅ Kopi — Rp18.000 · Makanan · 💼 GoPay [#k3d9a]` + tombol inline [✏️ Kategori] [💼 Kantong] [🗑 Hapus]. Format bisa diatur | P0 |
| CHAT-9 | Perintah: `/start`, `/help`, `/saldo`, `/hari`, `/minggu`, `/bulan` (ringkasan), `/budget`, `/undo`, `/hapus <id>`, `/edit <id> <nominal\|teks>`, `/grup`, `/dashboard` | P0 |
| CHAT-10 | Mengedit pesan yang sudah dikirim di Telegram akan memperbarui transaksinya (event `edited_message`) | P2 |

**Lapisan AI opsional (Gemini, feature flag `AI_ENABLED`):**
| ID | Kebutuhan | Prioritas |
|---|---|---|
| AI-1 | Fallback parsing: hanya dipanggil kalau parser aturan gagal menemukan nominal/kategori. Output JSON terstruktur (schema) dengan konteks daftar kategori & kantong grup | P2 |
| AI-2 | **Scan struk** (foto) → Gemini vision mengekstrak merchant, tanggal, total, item → **1 transaksi** (nominal = total, catatan = merchant + daftar item). Bot menampilkan preview [✅ Simpan] [✏️ Ubah] [❌ Batal] | P2 |
| AI-3 | Voice note Telegram → Gemini audio → teks → parser | P3 |
| AI-4 | Pertanyaan bebas ("pengeluaran makan bulan ini?", "boleh beli sepatu 300k?") | P3 |
| AI-5 | Kalau AI mati, kena rate limit, atau error: kembali ke parser aturan / bot meminta input manual. Bot tidak boleh gagal total | P2 |

> Catatan Gemini free tier: ada batas rate dan kuota harian, dan menurut ketentuan Google, data dari layanan gratis bisa dipakai untuk peningkatan produk. Jangan kirim data sensitif selain yang diperlukan. Cek ketentuan & limit terbaru di Google AI Studio sebelum mengaktifkan.

#### 5.4 Dashboard — Overview
| ID | Kebutuhan | Prioritas |
|---|---|---|
| OV-1 | Kartu Pemasukan, Pengeluaran, Selisih (default bulan berjalan, bisa ganti periode) | P0 |
| OV-2 | 5 transaksi terbaru + "Lihat semua" | P0 |
| OV-3 | Saldo per kantong + total | P0 |
| OV-4 | Status budget per kategori (kuning ≥ 75%, merah ≥ 90%) | P1 |
| OV-5 | Chart tren pengeluaran 30 hari | P1 |
| OV-6 | Selector grup aktif di sidebar + tombol "Catat via Telegram" | P0 |
| OV-7 | Streak harian (🔥 N hari) | P2 |

#### 5.5 Transaksi
| ID | Kebutuhan | Prioritas |
|---|---|---|
| TX-1 | List per tanggal dengan infinite scroll | P0 |
| TX-2 | Cari + filter: tipe, kategori, kantong, **anggota (oleh siapa)**, rentang tanggal | P0 |
| TX-3 | Tambah manual (modal form) | P0 |
| TX-4 | Edit (inline/modal) dan hapus, sesuai hak akses peran | P0 |
| TX-5 | Multi-select: hapus massal / ubah kategori massal | P1 |
| TX-6 | Badge sumber (Telegram/Web/Struk/Recurring), foto struk bisa dilihat | P1 |
| TX-7 | Ekspor CSV/XLSX sesuai filter | P1 |
| TX-8 | Impor CSV dengan template | P2 |
| TX-9 | Soft delete + undo (dipulihkan ≤ 30 hari) | P2 |

#### 5.6 Kantong (per grup)
| ID | Kebutuhan | Prioritas |
|---|---|---|
| WL-1 | CRUD: nama, tipe (Tunai/Bank/E-Wallet/Lainnya), saldo awal, alias untuk parser, ikon/warna | P0 |
| WL-2 | Satu kantong utama per grup | P0 |
| WL-3 | Saldo = awal + masuk − keluar ± transfer (dihitung di query, bukan disimpan) | P0 |
| WL-4 | Hapus kantong → transaksi dipindah ke kantong utama (konfirmasi) atau arsipkan | P0 |
| WL-5 | Koreksi saldo (`/saldo bca 2,3jt` → transaksi penyesuaian) | P2 |

#### 5.7 Kategori (per grup)
| ID | Kebutuhan | Prioritas |
|---|---|---|
| CT-1 | Seed kategori default + keyword bahasa Indonesia saat grup dibuat | P0 |
| CT-2 | CRUD: nama, jenis (masuk/keluar), ikon, warna | P0 |
| CT-3 | Keyword per kategori. Keyword unik dalam satu grup (validasi duplikat) | P0 |
| CT-4 | Keyword yang dipelajari dari jawaban user di bot (CHAT-3) tampil dan bisa dihapus | P1 |

#### 5.8 Budget
| ID | Kebutuhan | Prioritas |
|---|---|---|
| BG-1 | Budget per kategori per periode (mingguan/bulanan) | P1 |
| BG-2 | Progres terpakai / sisa / % | P1 |
| BG-3 | Notifikasi Telegram saat mencapai 80% dan 100% (sekali per periode per ambang) | P1 |

#### 5.9 Summary / Laporan
| ID | Kebutuhan | Prioritas |
|---|---|---|
| SM-1 | Periode: hari, minggu, bulan, tahun, custom. Awal bulan bisa diatur (tanggal gajian) | P0 |
| SM-2 | Pengeluaran per kategori (donut), sumber pemasukan | P0 |
| SM-3 | Perbandingan dengan periode sebelumnya | P1 |
| SM-4 | Tren 12 bulan (bar masuk vs keluar) | P1 |
| SM-5 | Breakdown per anggota (khusus grup bersama) | P1 |

#### 5.10 Recurring
| ID | Kebutuhan | Prioritas |
|---|---|---|
| RC-1 | CRUD: nama, nominal, kategori, kantong, frekuensi (harian/mingguan/bulanan/tahunan), mulai, akhir opsional | P1 |
| RC-2 | Scheduler di backend membuat transaksi pada `next_run_at`, lalu memberi notifikasi Telegram | P1 |
| RC-3 | Mode konfirmasi: bot bertanya [✅ Catat] [⏭ Lewati] | P2 |

#### 5.11 Hutang-Piutang (sederhana)
| ID | Kebutuhan | Prioritas |
|---|---|---|
| DB-1 | Catat hutang/piutang ke nama bebas (`/pinjam andi 100rb`, `/utang budi 50rb`) | P2 |
| DB-2 | Bayar sebagian/lunas, saldo bersih per orang | P2 |

#### 5.12 Notifikasi Terjadwal (Telegram)
| ID | Kebutuhan | Prioritas |
|---|---|---|
| NT-1 | Pengingat harian jam X kalau belum ada catatan hari itu | P1 |
| NT-2 | Ringkasan mingguan (Senin 08:00): total, kategori terbesar, vs minggu lalu | P1 |
| NT-3 | Alert transaksi besar & saldo kantong menipis | P2 |

#### 5.13 Pengaturan
| ID | Kebutuhan | Prioritas |
|---|---|---|
| ST-1 | Profil: nama tampilan, zona waktu (default Asia/Jakarta), tanggal awal periode | P0 |
| ST-2 | Akun terhubung (Telegram, Google) | P0 |
| ST-3 | Format balasan bot (ID, tanggal, sisa saldo kantong) | P1 |
| ST-4 | Jadwal & toggle notifikasi | P1 |
| ST-5 | Tema light/dark, install PWA | P2 |
| ST-6 | Ekspor seluruh data (JSON/CSV) | P1 |

### 6. Arsitektur & Tech Stack

```
[Telegram] ──webhook──▶ ┌─────────────────────────┐ ◀──REST/SSE── [Vue 3 PWA]
                        │  Rust backend (axum)    │
                        │  ├ api (REST + SSE)     │
                        │  ├ telegram (bot)       │
                        │  ├ parser (rules)       │──(opsional)──▶ Gemini API
                        │  └ scheduler (tokio)    │
                        └───────────┬─────────────┘
                                    │ sqlx
                              [PostgreSQL]   [File storage: lokal/S3 untuk foto struk]
```

| Layer | Pilihan | Alasan |
|---|---|---|
| Frontend | **Vue 3 + Vite + TypeScript**, Vue Router, Pinia, **TanStack Query (vue-query)**, Tailwind CSS, **Chart.js** (tree-shaken), `vite-plugin-pwa` | Ringan, cepat, PWA mudah |
| Backend | **Rust + axum + tokio** | Satu binary kecil, RAM rendah, murah di VPS |
| DB | **PostgreSQL + sqlx** (query diverifikasi saat compile, migration bawaan) | Agregasi laporan efisien |
| Bot | Klien Bot API tipis (`reqwest` + `serde`), webhook di produksi / polling di dev | Logika bot bisa dites tanpa jaringan |
| Scheduler | `tokio` interval / `tokio-cron-scheduler` di proses yang sama | Tanpa service tambahan |
| Realtime | **SSE** (axum `Sse`) untuk update dashboard saat transaksi masuk dari Telegram | Lebih sederhana dari WebSocket |
| Ekspor | `csv`, `rust_xlsxwriter` | |
| AI (opsional) | `reqwest` ke Gemini REST API, di balik trait `Parser` agar bisa diganti | |
| Deploy | **Podman** (`podman compose`: app + PostgreSQL 16 + Caddy untuk HTTPS) di VPS kecil | Lebih ringan, tanpa daemon; webhook Telegram butuh HTTPS |

**Struktur backend (usulan):**
```
backend/src/
  main.rs            # router, state, startup
  config.rs
  auth/              # telegram login verify, session, magic link
  api/               # handlers: transactions, wallets, categories, budgets, groups, reports, recurring
  telegram/          # Bot API client, webhook/polling, commands, callback queries
  parser/            # amount.rs, date.rs, keyword.rs, mod.rs (trait Parser), gemini.rs
  domain/            # model & business logic (shared by api & bot)
  jobs/              # recurring, reminders, weekly summary
  db/                # repositories (sqlx)
migrations/
```
Logika bisnis ada di `domain/` dan dipakai bersama oleh `api/` dan `bot/`, supaya aturan (hak akses, validasi) tidak terduplikasi.

### 7. Model Data
```
users(id, display_name, telegram_id UNIQUE NULL, telegram_username, google_sub UNIQUE NULL,
      timezone, period_start_day, active_group_id, reply_prefs jsonb, notif_prefs jsonb, created_at)
sessions(id, user_id, expires_at)
magic_links(token, user_id, expires_at, used_at)

groups(id, name, icon, is_personal, owner_id, created_at)
group_members(group_id, user_id, role[owner|member], notify_new_tx, joined_at)   PK(group_id,user_id)
group_invites(token, group_id, created_by, label, expires_at, used_by, used_at, revoked_at)

wallets(id, group_id, name, type[cash|bank|ewallet|other], initial_balance BIGINT,
        aliases text[], is_default, icon, color, archived_at)
categories(id, group_id, name, kind[income|expense], icon, color, keywords text[], is_system)

transactions(id, short_id, group_id, created_by, wallet_id, category_id,
             type[income|expense|transfer], amount BIGINT, fee BIGINT, to_wallet_id,
             note, occurred_on DATE, source[telegram|web|receipt|recurring|import],
             raw_text, attachment_path, tg_chat_id, tg_message_id,
             updated_by, deleted_at, created_at, updated_at)
  INDEX (group_id, occurred_on DESC) ; UNIQUE (group_id, short_id) ; UNIQUE (tg_chat_id, tg_message_id)

budgets(id, group_id, category_id, period[weekly|monthly], amount BIGINT)
budget_alerts_sent(budget_id, period_key, threshold)
recurring_rules(id, group_id, created_by, wallet_id, category_id, type, amount, note,
                frequency, start_date, end_date, next_run_on, require_confirm)
debts(id, group_id, created_by, counterparty, direction[lent|borrowed], amount, paid_amount, note, created_at)
pending_prompts(id, user_id, kind, payload jsonb, tg_message_id, expires_at)  -- kategori ambigu / preview struk
```
Aturan:
- Nominal dalam rupiah `BIGINT`.
- `occurred_on` dihitung dari timezone user.
- Setiap query wajib difilter `group_id` dan dicek keanggotaan.
- Webhook idempoten lewat `UNIQUE(tg_chat_id, tg_message_id)`.

### 8. Alur Utama
**Onboarding via Telegram**
1. User membuka bot dan menekan `/start`.
2. Akun + grup Personal dibuat. Seed kantong "Tunai" (utama) + kategori default.
3. Bot: "Halo! Coba ketik `kopi 18rb`" + tombol [Buka Dashboard] (magic link).

**Mencatat**
1. `kopi 18rb, parkir 5rb gopay`
2. Parser: nominal → keyword kategori → alias kantong.
3. Simpan, lalu SSE push ke dashboard. Notifikasi ke anggota grup (kalau grup bersama).
4. Bot membalas 2 baris + total hari ini.

**Kategori tidak dikenal**
1. `bayar arisan 200rb`
2. Bot: "Masuk kategori apa?" [Sosial] [Tagihan] [Lainnya] [Lihat semua…]
3. Setelah dipilih: "✅ Tersimpan. Ingat *arisan* → Sosial?" [Ya] [Tidak]

**Undang anggota**
1. Owner membuat link di dashboard dan mengirimkannya ke pasangan.
2. Pasangan membuka link → Login Telegram → konfirmasi gabung.
3. Bot memberi tahu: "Kamu bergabung ke grup Keluarga. Pakai /grup untuk pindah."

**Struk (kalau AI aktif)**
1. Kirim foto struk → "⏳ Membaca struk…"
2. Bot: "🧾 Indomaret · 23/12 · Total Rp87.500 (5 item) · Belanja · 💼 Tunai" [✅ Simpan] [✏️ Ubah] [❌ Batal]
3. Tersimpan sebagai 1 transaksi. Foto struk dilampirkan.

### 9. Kebutuhan Non-Fungsional
- **Kinerja:** balasan bot < 1 detik (tanpa AI), dashboard memuat < 2 detik, endpoint laporan < 300 ms untuk 50 ribu transaksi.
- **Keamanan:**
  - Verifikasi hash Telegram Login.
  - Header `X-Telegram-Bot-Api-Secret-Token` pada webhook.
  - Cookie httpOnly + SameSite + CSRF token.
  - Otorisasi per grup di setiap endpoint.
  - Rate limit login & webhook.
- **Privasi:** foto struk disimpan privat, diakses lewat endpoint terautentikasi. Kirim data ke Gemini seminimal mungkin.
- **Keandalan:** webhook idempoten. Proses AI dijalankan di task terpisah sehingga webhook langsung membalas 200. Kalau AI gagal, kembali ke parser aturan.
- **Operasional:** backup `pg_dump` harian, log terstruktur (`tracing`), health check `/healthz`.
- **Testing:** unit test parser (tabel kasus input → output, ini bagian paling kritis), integration test API dengan DB test.

### 10. Rencana Rilis
| Fase | Isi |
|---|---|
| **MVP (Fase 1)** | AUTH-1/2/4/5, GR-1–4, GR-6, parser CHAT-1–5, CHAT-8–9, Overview (OV-1–3, OV-6), Transaksi (TX-1–4), Kantong (WL-1–4), Kategori (CT-1–3), Summary (SM-1–2), Pengaturan (ST-1–2) |
| **Fase 2** | GR-5/7/8, CHAT-6/7, CT-4, Budget + alert, Recurring, notifikasi terjadwal (NT-1/2), ekspor (TX-7, ST-6), tren & perbandingan (SM-3–5), SSE realtime, PWA |
| **Fase 3** | Integrasi Gemini (AI-1/2/5: fallback parsing + scan struk), hutang-piutang, impor CSV, soft delete/undo, streak, koreksi saldo |
| **Backlog** | WhatsApp, voice note, Q&A AI, login Google, GR-9 |

> **Catatan Fase 2 — dikeluarkan dari MVP (descoped):** item berikut tercantum di tabel kebutuhan tapi tidak dikerjakan di MVP dan dipindah ke Fase 2:
> - SM-1: periode **custom** (MVP hanya hari, minggu, bulan, tahun + awal bulan yang bisa diatur).
> - CHAT-8: tombol **💼 Kantong** di balasan bot (MVP: ✏️ Kategori dan 🗑 Hapus).
> - OV-1: pilihan periode di Overview (MVP: selalu bulan berjalan sesuai awal bulan user).
> - GR-2 / WL-1: ikon dan warna untuk grup dan kantong.
> - §9 Rate limit login & webhook. Kebutuhan CSRF di §9 sudah terpenuhi lewat cookie `SameSite=Strict` + API mutasi yang hanya menerima JSON (lihat §11).

### 11. Keputusan Tambahan
- Kategori **per grup** (Opsi A). Grup baru otomatis diisi kategori default + keyword.
- Bot Telegram memakai klien Bot API tipis buatan sendiri (reqwest + serde), bukan teloxide, agar logika bot bisa dites tanpa jaringan. Mode `polling` untuk development, `webhook` untuk produksi.
- Proteksi CSRF: cookie `SameSite=Strict` + API mutasi hanya menerima `Content-Type: application/json`.
- Semua ID memakai `BIGSERIAL` (i64) supaya `callback_data` Telegram tetap ≤ 64 byte.
