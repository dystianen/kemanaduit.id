//! Data bawaan untuk grup baru: kantong Tunai dan kategori default.

use sqlx::PgConnection;

use crate::error::AppResult;

pub struct SeedCategory {
    pub name: &'static str,
    pub kind: &'static str,
    pub icon: &'static str,
    pub keywords: &'static [&'static str],
}

pub const DEFAULT_CATEGORIES: &[SeedCategory] = &[
    SeedCategory {
        name: "Makanan & Minuman",
        kind: "expense",
        icon: "🍜",
        keywords: &[
            "makan",
            "makanan",
            "nasi",
            "kopi",
            "ngopi",
            "minum",
            "sarapan",
            "jajan",
            "snack",
            "bakso",
            "mie",
            "ayam",
            "gofood",
            "grabfood",
            "shopeefood",
            "resto",
            "warteg",
        ],
    },
    SeedCategory {
        name: "Transportasi",
        kind: "expense",
        icon: "🚗",
        keywords: &[
            "bensin",
            "parkir",
            "tol",
            "ojek",
            "ojol",
            "gojek",
            "grab",
            "taksi",
            "kereta",
            "krl",
            "mrt",
            "busway",
            "transjakarta",
            "angkot",
            "servis motor",
        ],
    },
    SeedCategory {
        name: "Belanja",
        kind: "expense",
        icon: "🛍️",
        keywords: &[
            "belanja",
            "indomaret",
            "alfamart",
            "supermarket",
            "shopee",
            "tokopedia",
            "baju",
            "sepatu",
        ],
    },
    SeedCategory {
        name: "Tagihan",
        kind: "expense",
        icon: "🧾",
        keywords: &[
            "listrik",
            "pln",
            "token listrik",
            "air",
            "pdam",
            "internet",
            "wifi",
            "indihome",
            "pulsa",
            "kuota",
            "bpjs",
            "cicilan",
            "kartu kredit",
        ],
    },
    SeedCategory {
        name: "Rumah Tangga",
        kind: "expense",
        icon: "🏠",
        keywords: &[
            "sabun",
            "deterjen",
            "gas",
            "galon",
            "laundry",
            "sewa",
            "kos",
            "kontrakan",
        ],
    },
    SeedCategory {
        name: "Hiburan",
        kind: "expense",
        icon: "🎮",
        keywords: &["nonton", "bioskop", "netflix", "spotify", "game", "liburan"],
    },
    SeedCategory {
        name: "Kesehatan",
        kind: "expense",
        icon: "💊",
        keywords: &[
            "obat",
            "dokter",
            "apotek",
            "rumah sakit",
            "klinik",
            "vitamin",
        ],
    },
    SeedCategory {
        name: "Pendidikan",
        kind: "expense",
        icon: "📚",
        keywords: &["buku", "kursus", "sekolah", "spp", "kuliah"],
    },
    SeedCategory {
        name: "Sosial & Donasi",
        kind: "expense",
        icon: "🤝",
        keywords: &["sedekah", "zakat", "infaq", "donasi", "kondangan", "kado"],
    },
    SeedCategory {
        name: "Lainnya",
        kind: "expense",
        icon: "📦",
        keywords: &[],
    },
    SeedCategory {
        name: "Gaji",
        kind: "income",
        icon: "💼",
        keywords: &["gaji", "salary", "thr"],
    },
    SeedCategory {
        name: "Bonus",
        kind: "income",
        icon: "🎁",
        keywords: &["bonus", "insentif", "cashback"],
    },
    SeedCategory {
        name: "Penjualan",
        kind: "income",
        icon: "🏷️",
        keywords: &["jual", "penjualan", "laku", "omzet"],
    },
    SeedCategory {
        name: "Pemasukan Lain",
        kind: "income",
        icon: "💰",
        keywords: &["refund", "dikasih", "transfer masuk"],
    },
];

/// Membuat kantong `Tunai` (default) dan kategori default untuk `group_id`.
/// Dijalankan di koneksi/transaksi milik pemanggil.
pub async fn seed_group(conn: &mut PgConnection, group_id: i64) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO wallets (group_id, name, kind, aliases, is_default) \
         VALUES ($1, 'Tunai', 'cash', ARRAY['tunai','cash'], true)",
    )
    .bind(group_id)
    .execute(&mut *conn)
    .await?;
    for c in DEFAULT_CATEGORIES {
        let keywords: Vec<String> = c.keywords.iter().map(|k| k.to_string()).collect();
        sqlx::query(
            "INSERT INTO categories (group_id, name, kind, icon, keywords) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(group_id)
        .bind(c.name)
        .bind(c.kind)
        .bind(c.icon)
        .bind(keywords)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
