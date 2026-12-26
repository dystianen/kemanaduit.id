# Kemanaduit

Kemanaduit adalah aplikasi pencatat keuangan multi-user. Bot Telegram: [@northstar_money_bot](https://t.me/northstar_money_bot). Catat transaksi lewat bot Telegram dengan bahasa natural (mis. `kopi 18rb, parkir 5rb`), lalu lihat dan kelola datanya di dashboard web, termasuk grup bersama (keluarga/pasangan). Spesifikasi lengkap ada di [PRD.md](PRD.md).

## Arsitektur

- **Backend** (`backend/`): satu binary Rust (axum) berisi REST API `/api/*`, endpoint webhook `/telegram/webhook`, dan loop polling Telegram (dev). Database PostgreSQL 16 lewat sqlx, migrasi otomatis saat start.
- **Frontend** (`frontend/`): SPA Vue 3 + Vite + TypeScript, memanggil API dengan cookie session.
- **Produksi**: Caddy menyajikan SPA statis (HTTPS otomatis) dan meneruskan `/api`, `/telegram`, `/healthz` ke backend. Semuanya berjalan sebagai container Podman (`db`, `backend`, `web`) lewat `compose.yaml`.

## Setup dev

Prasyarat: Podman, Rust (stable), Node 22+.

```sh
podman machine start          # hanya macOS
./scripts/dev-db.sh           # Postgres 16 di localhost:5432
cp .env.example .env          # lalu sesuaikan; backend membaca env dari shell
# isi DATA_ENCRYPTION_KEY dan DATA_INDEX_KEY masing-masing dengan `openssl rand -base64 32`
cp .env backend/.env          # opsional, untuk `cargo run` / `cargo test`
```

Jalankan backend dan frontend di dua terminal:

```sh
cd backend && set -a && . ./.env && set +a && cargo run
cd frontend && npm install && npm run dev      # http://localhost:5173
```

### Bot Telegram (opsional di lokal)

1. Buat bot di [@BotFather](https://t.me/BotFather) (`/newbot`), isi `TELEGRAM_BOT_TOKEN` dan `TELEGRAM_BOT_USERNAME` di `.env`.
2. Biarkan `TELEGRAM_MODE=polling` agar bot bekerja tanpa webhook/domain publik.
3. Login dashboard di lokal: pakai **dev-login** (`DEV_LOGIN=true`) atau kirim `/dashboard` ke bot untuk mendapat link login sekali pakai. Login Widget Telegram hanya berfungsi di domain yang didaftarkan ke BotFather (`/setdomain`); kalau belum, widget menampilkan "Bot domain invalid".

### Login Google

1. Di [Google Cloud Console](https://console.cloud.google.com/apis/credentials) buat **OAuth client ID** tipe *Web application*.
2. Isi **Authorized JavaScript origins** dengan alamat web, misalnya `https://kemanaduit.id` dan `http://localhost:4173` (tidak perlu redirect URI).
3. Isi `GOOGLE_CLIENT_ID=…apps.googleusercontent.com` di `.env`, lalu restart backend. Tanpa variabel ini tombol Google disembunyikan.

Masuk dengan Google langsung membuat akun (dengan grup Personal). Telegram dihubungkan belakangan dari **Pengaturan → Akun Terhubung → Hubungkan**: web membuat link `t.me/<bot>?start=link_…` sekali pakai (15 menit). Sebaliknya, akun dari Telegram bisa menambah Google di halaman yang sama. Kalau akun Telegram/Google itu sudah punya akun lain, akun yang masih kosong digabung ke akun yang berisi data; kalau keduanya berisi data, penghubungan ditolak.

## Produksi di VPS (Podman)

1. Install `podman` dan `podman-compose` di VPS. (Di macOS/dev, `podman compose` memakai provider docker-compose.) Arahkan DNS domain ke VPS dan buka port 80/443.
2. Buat `.env` dari `.env.example` dan isi:
   - `DOMAIN=contoh.com`, `PUBLIC_URL=https://contoh.com`
   - `COOKIE_SECURE=true`, `DEV_LOGIN=false`, `TELEGRAM_MODE=webhook`
   - `TELEGRAM_BOT_TOKEN`, `TELEGRAM_BOT_USERNAME`, lalu `/setdomain` di BotFather ke domain ini
   - `GOOGLE_CLIENT_ID` (opsional, lihat [Login Google](#login-google))
   - `VAPID_PRIVATE_KEY` (opsional, untuk notifikasi push): buat sekali dengan `podman compose run --rm backend cash-tracker vapid-keys` dan jangan diganti lagi. `VAPID_SUBJECT` opsional (`mailto:…`, default `PUBLIC_URL`).
   - `TELEGRAM_WEBHOOK_SECRET` acak: `openssl rand -hex 24`
   - `POSTGRES_PASSWORD` acak, juga `openssl rand -hex 24` (aman untuk URL; compose menyusun `DATABASE_URL` otomatis)
   - `DATA_ENCRYPTION_KEY` dan `DATA_INDEX_KEY`, masing-masing `openssl rand -base64 32` (dua kunci berbeda). Cadangkan kedua kunci di tempat aman, terpisah dari backup database (lihat [Privasi & enkripsi](#privasi--enkripsi)).
3. Podman rootless tidak boleh membuka port di bawah 1024 secara default. Izinkan port 80/443 (sekali saja):
   ```sh
   sudo sysctl -w net.ipv4.ip_unprivileged_port_start=80
   echo 'net.ipv4.ip_unprivileged_port_start=80' | sudo tee /etc/sysctl.d/99-unprivileged-ports.conf
   ```
   Alternatifnya, jalankan Podman sebagai root (`sudo podman compose ...`).
4. Jalankan:
   ```sh
   podman compose up -d --build
   curl https://contoh.com/healthz     # ok
   ```
5. Daftarkan webhook Telegram: `./scripts/set-webhook.sh`
6. Di @BotFather jalankan `/setdomain` ke bot Anda dan isi domain produksi, agar Login Widget di halaman login berfungsi.

### Hidup kembali setelah reboot

Container sudah `restart: unless-stopped`, tetapi dengan Podman rootless perlu systemd. Opsi sederhana:

```sh
loginctl enable-linger $USER
systemctl --user enable --now podman-restart.service
```

Alternatif: unit per container lewat `podman generate systemd --new --files --name <container>` (letakkan di `~/.config/systemd/user/`, lalu `systemctl --user enable --now ...`), atau Quadlet (`~/.config/containers/systemd/*.container`).

### Backup harian

Buat folder `backups/`, lalu tambahkan ke `crontab -e` (jalankan dari root repo):

```cron
0 2 * * * cd /path/ke/cash-tracker && podman compose exec -T db pg_dump -U kemanaduit kemanaduit | gzip > backups/$(date +\%F).sql.gz
```

Ganti `kemanaduit` dengan `POSTGRES_USER`/`POSTGRES_DB` jika diubah. Restore: `gunzip -c backups/FILE.sql.gz | podman compose exec -T db psql -U kemanaduit kemanaduit`.

### Uji deploy secara lokal

```sh
DOMAIN=localhost HTTP_PORT=8088 HTTPS_PORT=8443 podman compose up -d --build
curl -k https://localhost:8443/healthz
```

## Privasi & enkripsi

**Yang dienkripsi.** Identitas akun disimpan terenkripsi (AES-256-GCM, nonce acak per nilai): nama tampilan, username Telegram, ID Telegram, dan label undangan grup. Pencarian user berdasarkan ID Telegram memakai *blind index* (HMAC-SHA256 dengan kunci terpisah), jadi ID aslinya tidak pernah tersimpan. Siapa pun yang melihat isi database, dump, atau backup tidak bisa tahu siapa pemilik akun. Di dashboard dan bot, nama tetap tampil normal untuk user sendiri dan anggota grupnya.

**Nama akun disamarkan, bukan hanya dienkripsi.** Nama dari Telegram atau Google hanya disimpan dalam bentuk tersamar, misalnya "Dystian En" jadi "Dy*** E***", dan email Google jadi "dy***@gmail.com". Username Telegram tidak disimpan sama sekali. Nama lengkap tidak pernah ditulis ke database, jadi tidak bisa dibaca siapa pun, termasuk pemilik server yang memegang kunci. Nama yang user ketik sendiri di Pengaturan tetap disimpan apa adanya (terenkripsi), karena itu pilihan user. Saat start, backend menyamarkan nama akun lama yang belum pernah diubah user (sekali, lalu `VACUUM FULL users`). Penyamaran ini tidak bisa dibatalkan.

**Yang tidak dienkripsi.** Data keuangan tetap plaintext: transaksi, jumlah, catatan, kantong, kategori, nama grup. Teks pesan chat asli tidak lagi disimpan sama sekali (`transactions.raw_text` dikosongkan).

**Siapa yang bisa membaca.** Siapa pun yang memegang database *dan* kedua kunci (`DATA_ENCRYPTION_KEY`, `DATA_INDEX_KEY`) bisa mendekripsi identitas. Karena itu:

- **Simpan kunci terpisah dari backup database.** Jangan taruh `.env` di folder `backups/` atau di penyimpanan yang sama dengan dump.
- **Kunci hilang = identitas akun tidak bisa dipulihkan.** Nama tidak bisa dibaca lagi dan user tidak bisa dicocokkan lagi dengan akun Telegram-nya (login lewat bot akan membuat akun baru). Cadangkan kedua kunci di tempat aman, mis. password manager.
- Backend menolak start kalau salah satu kunci tidak ada atau tidak valid (harus base64 32 byte).

**Rotasi kunci** belum diimplementasikan. Format data sudah menyediakan byte versi kunci di depan setiap nilai terenkripsi untuk keperluan itu; jangan ganti kunci pada database yang sudah berisi data.

**Migrasi data lama.** Saat start pertama setelah update, backend mengenkripsi kolom identitas lama lalu menghapus kolom plaintext-nya (sekali jalan, dalam satu transaksi; start berikutnya tidak melakukan apa-apa). Setelah kolom dihapus, backend menjalankan `VACUUM FULL users, group_invites, transactions` agar sisa data plaintext ikut hilang dari file tabel.

**Hancurkan salinan lama.** Semua salinan yang dibuat sebelum update masih berisi nama, username, dan ID Telegram dalam plaintext (serta teks pesan asli): dump/backup `pg_dump`, snapshot volume atau disk VPS, arsip WAL, dan backup fisik (mis. `pg_basebackup`). Hapus salinan tersebut setelah update berhasil.

**Pemeriksaan kunci.** Saat start, backend mencocokkan kunci dengan *canary* di tabel `app_meta`. Kalau kunci salah, backend menolak start dengan pesan "DATA_ENCRYPTION_KEY / DATA_INDEX_KEY tidak cocok dengan database", jadi tidak ada akun ganda atau data yang tak terbaca. Kunci uji dan kunci berisi satu byte berulang juga ditolak.


## Budget & pengingat

- **Budget bulanan per kategori pengeluaran**: atur di halaman Kategori (field "Budget bulanan") atau lewat bot `/budget makan 2jt` (`/budget makan off` untuk menghapus, `/budget` untuk melihat). Periode mengikuti tanggal gajian (`/gajian`). Bot memberi peringatan sekali per periode saat budget terpakai 80% dan 100%, termasuk untuk transaksi yang dicatat dari dashboard. Progresnya tampil di kartu Budget pada Ringkasan.
- **Pengingat harian** (default jam 20:00 waktu lokal): hanya dikirim kalau hari itu belum ada catatan.
- **Ringkasan mingguan**: Senin jam 08:00, berisi total minggu lalu, perbandingan dengan minggu sebelumnya, kategori terbesar, dan status budget.
- Atur di Pengaturan → Pengingat, atau `/pengingat` (`/reminder`): `/pengingat 21`, `/pengingat off`, `/pengingat mingguan off`.
- Scheduler berjalan di dalam backend (cek tiap menit) selama `TELEGRAM_MODE` bukan `off`.

## Target tabungan & hutang-piutang

- **Target tabungan** (menu Target Tabungan): nama, target, dan tenggat opsional. Kalau ada tenggat, aplikasi menghitung berapa yang perlu disisihkan per bulan. Setor dan ambil tercatat sebagai riwayat. Bot: `/target liburan 5jt`, `/nabung liburan 500rb`, `/ambil liburan 100rb`, `/target` (English: `/goal`, `/save`, `/withdraw`).
- **Uang target di kantong** (pilih saat membuat/mengubah target):
  - *Terpisah*: dicatat sendiri, tidak terhubung ke kantong.
  - *Sisihkan*: uang tetap di kantong biasa (mis. BCA) tapi ditandai untuk target. Kartu kantong menampilkan "Untuk target" dan "Bebas dipakai".
  - *Khusus*: kantong khusus tabungan (mis. Jago Kantong Liburan). Isi target = saldo kantong itu; setor/ambil otomatis jadi transfer dari/ke kantong lain (bot: `/nabung liburan 500rb dari bca`). Kantong ini tidak bisa dihapus selama dipakai target.
  - "Boleh beli nggak?" hanya memakai uang yang bebas: uang yang disisihkan dan saldo kantong khusus tidak dihitung.
- **Hutang-piutang** (menu Hutang-Piutang): piutang (orang lain ke kamu) dan hutang (kamu ke orang lain), dengan jatuh tempo opsional dan pembayaran bertahap. Bot: `/piutang andi 100rb makan`, `/hutang budi 50rb`, `/bayar andi 50rb` (tanpa nominal = lunasi semua), `/hutang` untuk melihat daftar (English: `/lent`, `/owe`, `/paid`, `/debts`).
- Hutang-piutang dicatat **terpisah dari kantong**, jadi tidak mengubah saldo.

## Boleh beli nggak?

- Tanya sebelum belanja: kartu **Boleh beli nggak?** di Ringkasan, atau bot `/bolehbeli sepatu 800rb` (English: `/canibuy`), atau langsung tanya "boleh beli sepatu 800rb?" (pertanyaan ini **tidak** dicatat sebagai pengeluaran).
- Dihitung dengan aturan tetap (tanpa AI) dari data grup aktif, sampai akhir periode gajian:
  uang longgar = saldo semua kantong − perkiraan pengeluaran (rata-rata harian 30 hari terakhir × sisa hari) − jatah target tabungan bulan ini (target bertenggat) − hutang yang jatuh tempo sebelum gajian.
- Jawaban: ✅ boleh (muat dengan nyaman), ⚠️ hati-hati (lebih dari separuh uang longgar, atau melewati budget kategorinya), ❌ tunda (uang longgar tidak cukup atau saldo kurang), lengkap dengan rinciannya.

## Transfer antar kantong

- Pindah saldo antar kantong (mis. BCA → GoPay, tarik tunai) **tanpa** tercatat sebagai pemasukan atau pengeluaran. Laporan dan budget tetap bersih.
- **Biaya admin** opsional dicatat sebagai pengeluaran biasa dari kantong asal (kategori Tagihan), jadi tetap terhitung di laporan.
- **Web**: tombol "Transfer" dan riwayat transfer di halaman Kantong (bisa diubah dan dihapus).
- **Bot**: `/transfer 500rb dari bca ke gopay admin 2500`, atau teks biasa yang diawali `transfer`/`tf`/`pindah`/`topup`/`tarik`: `tf 1jt bca ke jago`, `topup gopay 100rb dari bca`, `tarik tunai 300rb bca` (tujuan otomatis kantong tunai). Teks yang tidak menyebut dua kantong tetap dicatat seperti biasa ("transfer masuk 500rb" = pemasukan).
- Export Excel menambah sheet **Transfer** bila export tidak difilter per jenis, kategori, atau kata kunci.
- Menghapus kantong memindahkan transfernya ke kantong utama.

## Transaksi rutin

Halaman **Rutin** (atau `/rutin netflix 54rb tgl 15`, `/rutin futsal 50rb tiap senin`, `/rutin kos 1,5jt akhir bulan`, `/rutin hapus netflix` di bot) menyimpan tagihan, langganan, dan gaji yang berulang tiap minggu, bulan, atau tahun.
- **Catat otomatis**: di hari jatuh tempo (mulai jam 07.00 waktu pembuatnya) transaksinya dicatat sendiri dan pembuatnya diberi tahu di Telegram.
- **Ingatkan saja**: bot mengirim pesan dengan tombol **✅ Catat**. Tagihan ini tetap tercatat *belum dibayar* (dan muncul *telat N hari*) sampai dibayar atau dilewati.
- **Cicilan**: centang "Ini cicilan" lalu isi jumlah cicilan dan cicilan ke berapa sekarang (bot: `/rutin kredivo 500rb tgl 5 12x`, sudah jalan: `... 12x ke-4` atau `4/12`). Progres dan sisa nominal tampil, dan cicilan berhenti sendiri setelah lunas.
- **Tagihan & cicilan** di Overview: daftar tagihan periode ini (telat paling atas) dengan tombol **Catat** sekali klik (bisa sebelum atau sesudah bayar). Catat mencatat pengeluaran di tanggal jatuh temponya (atau hari ini kalau lebih awal). **Lewati** memajukan jadwal tanpa mencatat apa pun.
- Pengingat 0–7 hari sebelumnya. Tgl 31 = akhir bulan (Februari ikut tanggal terakhirnya).
- Tagihan rutin yang belum lewat ikut dihitung di "Boleh beli nggak?" (dan tidak dihitung dua kali di rata-rata harian).
- Scheduler tetap jalan walau `TELEGRAM_MODE=off`; hanya notifikasinya yang tidak terkirim.

## Impor mutasi bank

Di halaman **Transaksi** → **Impor mutasi**:
- **CSV** dari internet banking (KlikBCA, Livin', BRImo, BNI, dll.) diurai di browser; kolom tanggal/keterangan/nominal (atau debit/kredit, penanda DB/CR) ditebak otomatis, dan bisa dipilih manual kalau gagal.
- **PDF e-statement atau screenshot riwayat** dibaca Gemini (butuh `GEMINI_API_KEY`, memakai kuota scan harian).
- Pratinjau: kategori ditebak dari kata kunci, baris dengan tanggal+jenis+nominal yang sama dengan transaksi yang sudah ada ditandai *mungkin duplikat* dan tidak dicentang. Semua baris divalidasi dulu; kalau ada yang salah tidak ada yang tersimpan.

## Ringkasan: gambaran keseluruhan

Selain insight dan grafik kategori, halaman **Ringkasan** menampilkan:
- **Arus kas 6 bulan**: pemasukan vs pengeluaran per periode gajian, garis sisa, rata-rata, dan tingkat menabung.
- **Kekayaan bersih**: semua kantong + piutang + tabungan target terpisah − hutang, dengan komposisinya.
- **Komitmen bulanan**: total tagihan/langganan/cicilan per bulan, porsinya dari rata-rata pemasukan, dan kapan tiap cicilan lunas.
- **Target tabungan** (progres) dan **budget** periode yang dipilih.

## Insight pengeluaran

Kartu **Insight** di halaman Ringkasan (dan `/insight`, `/insight lalu` di bot) membandingkan periode yang dipilih dengan periode sebelumnya (periode berjalan dibanding hari yang sama periode lalu): perubahan total, persentase tabungan, kategori yang naik/turun, kategori terbesar, kebiasaan (catatan yang muncul ≥ 3 kali), akhir pekan vs hari biasa, dan transaksi terbesar. Kalau *ringkasan mingguan* aktif, insight periode lalu dikirim otomatis jam 08.00 di hari pertama periode baru.

## Patungan (split bill)

Kamu bayar dulu, lalu dibagi: tombol **Patungan** di halaman Hutang-Piutang, atau bot `/patungan makan 300rb andi budi` / teks `makan 300rb dibagi 3`.
- Bagianmu dicatat sebagai **pengeluaran** biasa; bagian orang lain jadi **piutang** ("Patungan: makan malam").
- Dibagi rata, atau atur nominal per orang. Sisa pembulatan ikut bagianmu. Pilih "Cuma talangin" kalau kamu tidak ikut menanggung.
- Di bot, `dibagi N` tanpa nama membuat satu piutang gabungan ("2 teman").

## XP, level & runtutan

Biar semangat mencatat. Kartu **Level & runtutan** di Overview menampilkan level, progres XP, api runtutan, dan 7 hari terakhir. Di grup bersama ada daftar runtutan dan level tiap anggota (tanpa nominal).

- **Runtutan**: jumlah hari berturut-turut kamu mencatat minimal 1 transaksi (web atau bot), dihitung per zona waktu user. Bolos **1 hari per minggu** dimaafkan otomatis (ikon ☕). Hari ini yang belum dicatat tidak memutus runtutan.
- **XP**: mencatat +10 (maks 5 per hari), bonus catatan pertama tiap hari +2 per hari runtutan (maks +20), setor tabungan +15 (sekali per target per hari), tagihan dicatat sebelum jatuh tempo +10, sebulan tanpa budget jebol +50 per grup. Transaksi otomatis dari jadwal rutin tidak dihitung.
- **Level**: 100, 300, 600, 1000… XP, dengan gelar Pemula → Pencatat → Rajin → Teliti → Hemat → Cermat → Juragan → Sultan.
- Bot: balasan setelah mencatat menampilkan `✨ +12 XP · 🔥 5 hari`, ditambah ucapan saat naik level atau mencapai runtutan 7/30/100/200/365 hari. `/xp` menampilkan ringkasannya. Pengingat malam menyebut runtutan yang akan putus.
- Web: notifikasi muncul saat naik level atau mencapai runtutan tersebut.

## Tantangan hemat mingguan

Tiap Senin, kartu **Tantangan minggu ini** di Overview (atau `/tantangan` di bot) menawarkan 3 tantangan yang disusun dari 4 minggu terakhir. User memilih 1, berlaku Senin–Minggu.

- **Per grup**: Personal dan tiap grup keluarga punya tantangan sendiri (mengikuti grup yang aktif). Di grup keluarga tiap anggota memilih tantangannya sendiri dan dihitung dari transaksi yang **dia catat sendiri**.
- **Papan keluarga**: di grup bersama, kartu menampilkan tiap anggota beserta tantangan dan progresnya, pengeluarannya minggu ini, dan peringatan kalau pengeluarannya melaju lebih dari 25% di atas kecepatan biasanya (misalnya "Pengeluaran Raka minggu ini lebih cepat dari biasanya… Coba direm dulu."). Yang perlu perhatian tampil paling atas.

- Jenisnya: kategori terbesar maks 80% dari biasanya, total pengeluaran maks 90% dari biasanya, N hari tanpa pengeluaran (biasanya + 1), setor ke target tabungan, atau mencatat 6 dari 7 hari (untuk user baru).
- Progres terlihat langsung. Batas pengeluaran yang terlewati ditandai merah. Tantangan "hari tanpa belanja", "setor tabungan", dan "catat 6 hari" langsung selesai begitu tercapai, sedangkan tantangan batas pengeluaran dinilai setelah minggunya habis.
- Berhasil = XP (+70 sampai +120). Hasil minggu lalu ditampilkan di kartu dan di ringkasan mingguan bot.

## Tag grup di bot

Tambahkan `#namagrup` di pesan untuk mencatat ke grup lain tanpa pindah grup aktif: `bakso 20rb #keluarga`, `/hari #keluarga`. `#pribadi` = grup Personal. Pesan berisi tag saja (`#keluarga`) memindah grup aktif.

## Scan struk

- **Bot**: kirim foto struk (boleh pakai caption kantong, mis. "pakai gopay"). Bot membaca total, toko, tanggal, dan kategori lalu langsung mencatat pengeluaran.
- **Web**: tombol "Scan struk" di form tambah transaksi. Hasilnya hanya mengisi form, jadi masih bisa dicek dulu sebelum disimpan.
- Butuh `GEMINI_API_KEY` (Google AI Studio). Model bisa diganti lewat `GEMINI_MODEL` (default `gemini-3.5-flash-lite`). Tanpa key, fitur ini otomatis mati.
- Batas 30 scan per pengguna per 24 jam. Ukuran gambar maksimal 8 MB (web mengecilkan foto dulu sebelum upload).
- Privasi: gambar dikirim ke Google Gemini untuk dibaca dan **tidak disimpan** oleh Kemanaduit. Catatan: di tier gratis Gemini, Google dapat memakai data untuk meningkatkan produknya. Pakai tier berbayar kalau itu jadi masalah.

## Bahasa / Language

Bot, pesan error API, dan ekspor Excel tersedia dalam Bahasa Indonesia (default) dan English. Akun baru mengikuti bahasa klien Telegram (`en`/`en-*` → English) atau bahasa browser saat login web; setelah itu ganti lewat `/bahasa` (alias `/language`) di bot atau `PATCH /api/me {"language": "en"}`. Semua perintah bot menerima nama Indonesia maupun Inggris (`/saldo` = `/balance`, `/hapus` = `/delete`, …), dan parser memahami `25k`, `5m`, `45 thousand` selain `25rb`/`5jt`.

## Install sebagai aplikasi (PWA)

Dashboard bisa dipasang ke layar utama/desktop dan dibuka seperti aplikasi (tanpa bar browser). Syaratnya **HTTPS** (atau `http://localhost`): service worker dan install tidak jalan di alamat `http://` biasa, termasuk IP LAN seperti `http://192.168.x.x:5173`. Di produksi Caddy sudah memberi HTTPS.

- **Android (Chrome):** buka dashboard → menu ⋮ → **Install app** / **Tambahkan ke layar utama**. Bisa juga lewat **Pengaturan → Install Aplikasi → Install Kemanaduit** (atau kartu kecil di Overview).
- **iOS/iPadOS (Safari):** tap tombol **Share** (kotak dengan panah ke atas) → **Add to Home Screen** → **Add**. iOS tidak punya tombol install otomatis.
- **Desktop (Chrome/Edge):** klik ikon install di address bar, atau **Pengaturan → Install Aplikasi**.

Saat ada deploy baru, aplikasi yang terbuka menampilkan "Versi baru Kemanaduit tersedia" dengan tombol **Muat ulang** (cek otomatis tiap jam). Data `/api/*` tidak pernah di-cache oleh service worker, hanya kerangka aplikasinya (JS, CSS, font, ikon).

Ikon PWA dibuat dari `frontend/public/pwa-icon.svg` dan `pwa-maskable.svg`; setelah mengubahnya jalankan `npm run generate-pwa-assets` lalu commit PNG-nya.

### Uji PWA di HP saat dev

Service worker hanya aktif di hasil build (`npm run dev` sengaja tanpa SW). `vite preview` meneruskan `/api` ke backend `:8080` sama seperti dev server (`preview.proxy` di `vite.config.ts`).

```sh
cd frontend && npm run build && npm run preview -- --host    # http://localhost:4173
cloudflared tunnel --url http://localhost:4173               # terminal lain: URL https://*.trycloudflare.com
```

Buka URL `https://….trycloudflare.com` di HP (domain itu sudah diizinkan di `preview.allowedHosts`). Login pakai dev-login (`DEV_LOGIN=true`) atau link `/dashboard` dari bot. Untuk melihat perubahan, build ulang lalu tap **Muat ulang** di kartu update.

## Tes

```sh
# backend (butuh ./scripts/dev-db.sh dan DATABASE_URL)
cd backend && set -a && . ./.env && set +a
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test

# frontend
cd frontend && npm run lint && npm run typecheck && npm run test
```

CI (`.github/workflows/ci.yml`) menjalankan kedua gate di atas pada setiap push dan pull request.

## Kredit

- Foto latar dashboard: [Levente Gyulai](https://unsplash.com/@gyulailevi) di [Unsplash](https://unsplash.com/photos/0Lmk3BC5GEE) (Unsplash License). File: `frontend/public/bg/`.
