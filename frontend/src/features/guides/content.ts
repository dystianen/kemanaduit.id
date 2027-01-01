/*
 * Public pages written for people searching Google ("aplikasi catat keuangan", "catat keuangan
 * telegram", …). Each targets one search phrase, is prerendered to static HTML at build time
 * (scripts/prerender.mjs) and listed in the sitemap. Indonesian only: that is who searches
 * for these words. Plain text, rendered without v-html.
 */

export interface ChatLine {
  message: string
  result: string
}

export interface GuideSection {
  heading: string
  paragraphs?: string[]
  list?: string[]
  chat?: ChatLine[]
}

export interface Guide {
  /** URL path, also the key the page is looked up by. */
  path: string
  /** Document title, ~60 characters. */
  title: string
  /** Meta description, ~150 characters. */
  description: string
  /** Short name for links between pages. */
  linkLabel: string
  h1: string
  lead: string
  /** 'article' is a how-to; 'app' describes what the app does for one use. */
  kind: 'app' | 'article'
  sections: GuideSection[]
  faq: { q: string; a: string }[]
}

export const SITE_URL = 'https://kemanaduit.id'
export const BOT_URL = 'https://t.me/kemanaduitid_bot'

export const guides: Guide[] = [
  {
    path: '/aplikasi-catat-keuangan',
    title: 'Aplikasi Catat Keuangan Gratis, Cukup Lewat Chat | Kemanaduit',
    description:
      'Kemanaduit (Kemana Duit) adalah aplikasi catat keuangan gratis: kirim “kopi 18rb” lewat chat, kategori tercatat otomatis, lengkap dengan budget dan laporan bulanan.',
    linkLabel: 'Aplikasi catat keuangan',
    h1: 'Aplikasi catat keuangan yang cukup diajak chat',
    lead: 'Kebanyakan orang berhenti mencatat keuangan bukan karena malas, tapi karena repot: buka aplikasi, pilih kategori, isi nominal, simpan. Kemanaduit memangkas semuanya jadi satu kalimat. Ketik “makan siang 25rb”, selesai.',
    kind: 'app',
    sections: [
      {
        heading: 'Catat pemasukan dan pengeluaran dengan kalimat biasa',
        paragraphs: [
          'Kamu tidak perlu mengisi formulir. Kemanaduit membaca nominal, menebak kategori, dan memilih kantong (Tunai, BCA, GoPay, dan lainnya) dari kalimat yang kamu tulis. Bisa lewat bot Telegram, bisa juga langsung di aplikasi web.',
        ],
        chat: [
          { message: 'kopi susu 18rb', result: 'Rp18.000 tercatat di Makanan & Minuman.' },
          {
            message: 'makan 25rb, parkir 2k',
            result: 'Dua pengeluaran sekaligus: Makanan & Minuman dan Transportasi.',
          },
          { message: 'bensin 50rb pake bca', result: 'Diambil dari kantong BCA, bukan Tunai.' },
          { message: '+gaji 6jt', result: 'Tanda + di depan menjadikannya pemasukan.' },
        ],
      },
      {
        heading: 'Laporan keuangan tersusun sendiri',
        paragraphs: [
          'Setiap catatan langsung masuk ke dashboard: saldo tiap kantong, total pemasukan dan pengeluaran, grafik per kategori, serta arus kas enam bulan terakhir. Kamu bisa melihat ringkasan harian, mingguan, bulanan, sampai tahunan tanpa membuat rumus apa pun.',
          'Setiap Senin, Kemanaduit mengirim ringkasan minggu lalu. Insight otomatis menunjukkan kategori yang naik, kebiasaan yang berulang, dan hari paling boros.',
        ],
      },
      {
        heading: 'Fitur yang membantu kebiasaan mencatat bertahan',
        list: [
          'Budget per kategori, dengan pengingat saat hampir habis dan saat sudah terlewati.',
          'Tagihan rutin seperti listrik, internet, dan langganan, dicatat otomatis atau diingatkan saat jatuh tempo.',
          'Target tabungan yang menghitung berapa perlu disisihkan tiap bulan.',
          'Scan struk: kirim foto, totalnya dibaca otomatis.',
          'Impor mutasi bank dari CSV, PDF, atau screenshot, dan ekspor ke Excel kapan saja.',
          'Catatan hutang, piutang, dan patungan.',
          'Periode bulanan yang mengikuti tanggal gajian, bukan selalu tanggal 1.',
        ],
      },
      {
        heading: 'Tidak perlu install aplikasi',
        paragraphs: [
          'Kemanaduit berjalan di Telegram dan di browser. Masuk dengan akun Telegram atau Google, lalu akunmu langsung siap dengan kantong Tunai dan kategori yang umum dipakai. Kalau mau, dashboard bisa dipasang di layar utama HP dan dibuka seperti aplikasi biasa.',
        ],
      },
    ],
    faq: [
      {
        q: 'Apakah aplikasi catat keuangan Kemanaduit gratis?',
        a: 'Ya. Kemanaduit bisa dipakai gratis, baik lewat bot Telegram maupun aplikasi web.',
      },
      {
        q: 'Apakah bisa dipakai di Android dan iPhone?',
        a: 'Bisa. Kemanaduit berjalan di Telegram dan browser, jadi bisa dipakai di Android, iPhone, maupun laptop. Dashboard-nya juga bisa dipasang di layar utama HP.',
      },
      {
        q: 'Apakah data keuangan saya aman?',
        a: 'Identitas akun seperti ID Telegram disimpan terenkripsi, dan nama dari Telegram atau Google hanya disimpan dalam bentuk tersamar, misalnya “An*** S***”. Pesan aslimu juga tidak disimpan, hanya hasil catatannya.',
      },
    ],
  },
  {
    path: '/catat-keuangan-telegram',
    title: 'Catat Keuangan Lewat Telegram: Bot Pencatat Pengeluaran | Kemanaduit',
    description:
      'Catat pengeluaran dan pemasukan lewat bot Telegram Kemanaduit. Kirim “kopi 18rb”, kategori tercatat otomatis, lalu lihat laporannya di dashboard. Gratis.',
    linkLabel: 'Catat keuangan lewat Telegram',
    h1: 'Catat keuangan lewat Telegram, semudah kirim chat',
    lead: 'Telegram sudah kamu buka berkali-kali sehari. Dengan bot Kemanaduit, aplikasi chat itu sekaligus jadi buku kas: kirim pengeluaran seperti mengirim pesan ke teman, bot mencatat dan membalas dalam hitungan detik.',
    kind: 'app',
    sections: [
      {
        heading: 'Cara mulai',
        list: [
          'Buka bot @kemanaduitid_bot di Telegram dan tekan Start.',
          'Kirim pengeluaran pertamamu, misalnya “makan siang 25rb”.',
          'Bot membalas dengan kategori dan kantong yang dipakai. Salah tebak? Ganti dengan satu ketukan.',
          'Buka dashboard di kemanaduit.id untuk melihat semua catatanmu tersusun rapi.',
        ],
      },
      {
        heading: 'Contoh pesan yang dimengerti bot',
        paragraphs: [
          'Tulis seperti kamu ngomong. Angka bisa ditulis “25rb”, “25k”, “25.000”, atau “1,5jt”.',
        ],
        chat: [
          { message: 'kopi 18rb', result: 'Pengeluaran Rp18.000, Makanan & Minuman.' },
          { message: 'makan 25rb, parkir 2k', result: 'Dua transaksi dalam satu pesan.' },
          { message: '+freelance 400k', result: 'Pemasukan Rp400.000.' },
          { message: '📷 foto struk', result: 'Total belanja dibaca otomatis dari foto.' },
          { message: '/bulan', result: 'Ringkasan bulan ini per kategori.' },
          {
            message: '/bolehbeli sepatu 800rb',
            result: 'Bot menghitung apakah aman sampai gajian berikutnya.',
          },
        ],
      },
      {
        heading: 'Kenapa lewat Telegram lebih konsisten',
        paragraphs: [
          'Mencatat keuangan gagal biasanya di detik-detik pertama: terlalu banyak langkah sebelum angka tersimpan. Di Telegram, jaraknya cuma satu pesan. Bot juga mengingatkan kalau kamu belum mencatat hari itu, mengirim ringkasan mingguan tiap Senin, dan memberi tahu saat budget kategori hampir habis.',
          'Kata yang belum dikenal bot bisa diajarkan sekali. Setelah itu “zumba 50rb”, misalnya, langsung masuk ke kategori pilihanmu.',
        ],
      },
      {
        heading: 'Tidak pakai Telegram?',
        paragraphs: [
          'Masuk saja dengan akun Google di kemanaduit.id. Di aplikasi web kamu bisa mengetik kalimat yang sama, seperti “kopi 18rb, parkir 2k”, tanpa mengisi formulir.',
        ],
      },
    ],
    faq: [
      {
        q: 'Apa nama bot Telegram Kemanaduit?',
        a: 'Nama botnya @kemanaduitid_bot. Cari di Telegram atau buka t.me/kemanaduitid_bot, lalu tekan Start.',
      },
      {
        q: 'Apakah bot bisa dipakai di grup Telegram?',
        a: 'Untuk mencatat bareng keluarga atau pasangan, gunakan fitur Grup di Kemanaduit. Setiap anggota tetap mencatat dari chat pribadinya dengan bot, lalu catatannya masuk ke grup yang sedang aktif, atau ke grup yang disebut dengan tag, misalnya “sayur 35rb #keluarga”.',
      },
      {
        q: 'Apakah pesan saya disimpan?',
        a: 'Tidak. Bot hanya menyimpan hasilnya: nominal, kategori, kantong, dan catatan singkat.',
      },
    ],
  },
  {
    path: '/aplikasi-keuangan-keluarga',
    title: 'Aplikasi Keuangan Keluarga, Catat Bareng Pasangan | Kemanaduit',
    description:
      'Catat keuangan keluarga bareng pasangan di satu tempat. Setiap anggota mencatat lewat chat, pengeluaran rumah tangga terkumpul otomatis, terpisah dari catatan pribadi.',
    linkLabel: 'Aplikasi keuangan keluarga',
    h1: 'Aplikasi keuangan keluarga untuk catat bareng pasangan',
    lead: 'Masalah keuangan rumah tangga sering bukan soal kurang uang, tapi tidak tahu uangnya ke mana. Apalagi kalau belanja dilakukan berdua: satu bayar listrik, satu belanja dapur, dan tidak ada yang punya gambaran utuh.',
    kind: 'app',
    sections: [
      {
        heading: 'Satu catatan bersama, tetap ada ruang pribadi',
        paragraphs: [
          'Di Kemanaduit kamu bisa membuat grup untuk keluarga, pasangan, atau usaha kecil. Undang anggota lewat tautan. Pengeluaran yang dicatat ke grup terlihat oleh semua anggota, sementara catatan pribadimu tetap terpisah dan hanya bisa kamu lihat sendiri.',
        ],
      },
      {
        heading: 'Setiap anggota cukup kirim chat',
        paragraphs: [
          'Tidak perlu satu orang yang jadi “bendahara” dan menyalin semua nota. Siapa pun yang belanja cukup mengirim pesan seperti “sayur 35rb” ke bot atau mengetiknya di aplikasi. Setiap transaksi mencatat siapa yang membayar.',
        ],
        chat: [
          {
            message: 'belanja dapur 180rb #keluarga',
            result: 'Masuk ke grup Keluarga, dicatat atas namamu.',
          },
          {
            message: 'listrik 450rb',
            result: 'Tagihan rumah tercatat, semua anggota bisa melihat.',
          },
        ],
      },
      {
        heading: 'Yang membantu mengatur uang rumah tangga',
        list: [
          'Budget bulanan per kategori, misalnya dapur, transport, dan sekolah anak.',
          'Tagihan rutin yang diingatkan sebelum jatuh tempo.',
          'Target tabungan bersama, seperti dana darurat atau liburan keluarga.',
          'Ringkasan mingguan dan bulanan yang bisa dilihat semua anggota.',
          'Periode bulanan mengikuti tanggal gajian.',
        ],
      },
      {
        heading: 'Cara memulai',
        list: [
          'Masuk ke kemanaduit.id dengan akun Telegram atau Google.',
          'Buka menu Grup, buat grup baru, misalnya “Keluarga”.',
          'Bagikan tautan undangan ke pasangan atau anggota keluarga.',
          'Mulai catat. Pilih grup aktif, atau tambahkan tag seperti #keluarga di pesan, supaya transaksinya masuk ke catatan bersama.',
        ],
      },
    ],
    faq: [
      {
        q: 'Apakah pasangan saya bisa melihat catatan pribadi saya?',
        a: 'Tidak. Anggota grup hanya melihat transaksi yang dicatat ke grup itu. Catatan pribadimu tetap hanya terlihat olehmu.',
      },
      {
        q: 'Berapa orang yang bisa masuk ke satu grup?',
        a: 'Satu grup bisa berisi beberapa anggota, cocok untuk pasangan, keluarga, atau usaha kecil.',
      },
      {
        q: 'Apakah anggota keluarga harus punya Telegram?',
        a: 'Tidak wajib. Anggota bisa masuk dengan akun Google dan mencatat lewat aplikasi web.',
      },
    ],
  },
  {
    path: '/cara-mencatat-pengeluaran-harian',
    title: 'Cara Mencatat Pengeluaran Harian Supaya Konsisten | Kemanaduit',
    description:
      'Panduan praktis mencatat pengeluaran harian: kapan mencatat, kategori apa yang dipakai, dan cara membaca hasilnya supaya keuangan pribadi lebih terkendali.',
    linkLabel: 'Cara mencatat pengeluaran harian',
    h1: 'Cara mencatat pengeluaran harian supaya tidak berhenti di minggu kedua',
    lead: 'Hampir semua orang pernah mencoba mencatat pengeluaran, dan hampir semua berhenti setelah beberapa hari. Kuncinya bukan disiplin besar, tapi membuat pencatatan cukup ringan sampai tidak terasa seperti pekerjaan.',
    kind: 'article',
    sections: [
      {
        heading: '1. Catat saat itu juga, bukan malam hari',
        paragraphs: [
          'Menunda pencatatan sampai malam membuat banyak transaksi kecil terlupa: parkir, jajan, ongkir. Padahal yang kecil-kecil inilah yang paling sering membuat bulan terasa “bocor”. Biasakan mencatat dalam satu menit setelah membayar.',
          'Supaya realistis, pakai alat yang selalu ada di tangan. Karena itu mencatat lewat aplikasi chat jauh lebih mudah dipertahankan daripada membuka spreadsheet.',
        ],
      },
      {
        heading: '2. Pakai sedikit kategori saja',
        paragraphs: [
          'Terlalu banyak kategori membuat kamu ragu setiap kali mencatat. Mulailah dengan 6–8 kategori besar, lalu tambah kalau memang perlu.',
        ],
        list: [
          'Makanan & minuman',
          'Transportasi',
          'Belanja kebutuhan rumah',
          'Tagihan (listrik, air, internet, pulsa)',
          'Hiburan dan langganan',
          'Kesehatan',
          'Cicilan dan hutang',
          'Lain-lain',
        ],
      },
      {
        heading: '3. Pisahkan kantong uangmu',
        paragraphs: [
          'Catat dari mana uangnya keluar: tunai, rekening bank, atau dompet digital. Dengan begitu saldo di catatan bisa dicocokkan dengan saldo asli, dan kamu cepat sadar kalau ada transaksi yang terlewat. Pindah saldo antar kantong, misalnya isi GoPay dari BCA, jangan dicatat sebagai pengeluaran.',
        ],
      },
      {
        heading: '4. Tinjau seminggu sekali',
        paragraphs: [
          'Catatan baru berguna kalau dibaca. Luangkan lima menit tiap minggu untuk melihat tiga hal: kategori terbesar, pengeluaran yang tidak direncanakan, dan apakah ada pola, misalnya jajan kopi setiap hari kerja. Dari situ tentukan satu perubahan kecil untuk minggu berikutnya.',
        ],
      },
      {
        heading: '5. Pasang budget untuk kategori yang paling bocor',
        paragraphs: [
          'Tidak perlu membuat anggaran untuk semua hal. Pilih satu atau dua kategori yang paling sering melewati batas, beri budget bulanan, lalu pantau. Pengingat saat budget hampir habis jauh lebih efektif daripada menyesal di akhir bulan.',
        ],
      },
      {
        heading: 'Mencatat dalam lima detik dengan Kemanaduit',
        paragraphs: [
          'Kemanaduit dibuat untuk semua langkah di atas. Kirim “kopi 18rb” ke bot Telegram atau ketik di aplikasi, dan nominal, kategori, serta kantongnya tercatat sendiri. Ringkasan mingguan dikirim tiap Senin, budget mengingatkan saat hampir habis, dan pengingat harian muncul kalau kamu belum mencatat.',
        ],
        chat: [
          {
            message: 'makan 25rb, parkir 2k',
            result: 'Dua pengeluaran tercatat dalam satu pesan.',
          },
          { message: '/minggu', result: 'Ringkasan minggu ini per kategori.' },
        ],
      },
    ],
    faq: [
      {
        q: 'Lebih baik mencatat pengeluaran di buku, Excel, atau aplikasi?',
        a: 'Yang terbaik adalah yang paling mungkin kamu pakai setiap hari. Buku dan Excel fleksibel tapi perlu usaha lebih, sementara aplikasi yang bisa dipakai lewat chat membuat mencatat cukup beberapa detik.',
      },
      {
        q: 'Apakah pengeluaran kecil seperti parkir perlu dicatat?',
        a: 'Perlu. Pengeluaran kecil yang berulang sering jadi penyebab utama uang habis lebih cepat dari perkiraan.',
      },
      {
        q: 'Berapa lama sampai mencatat jadi kebiasaan?',
        a: 'Biasanya beberapa minggu. Pengingat harian dan runtutan (streak) membantu menjaga kebiasaan di minggu-minggu awal.',
      },
    ],
  },
  {
    path: '/catat-hutang-piutang',
    title: 'Aplikasi Catat Hutang Piutang dan Patungan Gratis | Kemanaduit',
    description:
      'Catat siapa pinjam ke siapa, cicilannya, dan bagi tagihan patungan dengan teman. Bagianmu jadi pengeluaran, bagian teman jadi piutang. Gratis di Kemanaduit.',
    linkLabel: 'Catat hutang piutang',
    h1: 'Catat hutang, piutang, dan patungan tanpa canggung',
    lead: 'Meminjamkan uang ke teman itu mudah, mengingat dan menagihnya yang susah. Kemanaduit mencatat siapa pinjam ke siapa, berapa yang sudah dicicil, dan berapa sisanya, supaya tidak ada yang terlupa.',
    kind: 'app',
    sections: [
      {
        heading: 'Hutang dan piutang di satu daftar',
        paragraphs: [
          'Setiap hutang atau piutang punya nama orang, nominal, dan riwayat cicilan. Sisa yang belum lunas selalu terlihat, jadi kamu tahu persis berapa yang masih harus dibayar atau ditagih.',
        ],
      },
      {
        heading: 'Bagi tagihan makan bareng',
        paragraphs: [
          'Habis makan bareng dan kamu yang bayar dulu? Catat patungannya. Bagianmu masuk sebagai pengeluaran, bagian teman-teman otomatis jadi piutang atas nama mereka.',
        ],
        chat: [
          {
            message: '/patungan makan 300rb andi budi',
            result: 'Rp100.000 jadi pengeluaranmu, Andi dan Budi masing-masing berutang Rp100.000.',
          },
        ],
      },
      {
        heading: 'Cicilan tercatat di kantong yang benar',
        paragraphs: [
          'Saat teman membayar sebagian, catat cicilannya dan pilih kantong tujuan, misalnya rekening BCA. Saldo kantong ikut diperbarui, dan sisa piutangnya berkurang.',
        ],
      },
    ],
    faq: [
      {
        q: 'Apakah teman saya perlu punya akun Kemanaduit?',
        a: 'Tidak. Cukup tulis namanya. Hutang dan piutang di catatan pribadimu hanya terlihat olehmu.',
      },
      {
        q: 'Apakah bisa mencatat cicilan sebagian?',
        a: 'Bisa. Setiap pembayaran dicatat sebagai cicilan, dan sisa yang belum lunas dihitung otomatis.',
      },
    ],
  },
]

export function findGuide(path: string): Guide | undefined {
  const clean = path.replace(/\/+$/, '') || '/'
  return guides.find((g) => g.path === clean)
}
