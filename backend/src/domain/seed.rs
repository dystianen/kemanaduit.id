//! Data bawaan untuk grup baru: kantong Tunai dan kategori default.

use sqlx::PgConnection;

use crate::{error::AppResult, i18n::Lang};

pub struct SeedCategory {
    pub name: &'static str,
    pub kind: &'static str,
    pub icon: &'static str,
    pub keywords: &'static [&'static str],
    /// Name used when the group owner's language is English.
    pub name_en: &'static str,
    /// Extra English keywords (added to `keywords`) for English owners.
    pub keywords_en: &'static [&'static str],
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
        name_en: "Food & Drinks",
        keywords_en: &["coffee", "lunch", "dinner", "breakfast", "food"],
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
        name_en: "Transport",
        keywords_en: &["parking", "fuel", "taxi", "train", "bus"],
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
        name_en: "Shopping",
        keywords_en: &["groceries", "shopping", "clothes", "shoes"],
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
            "biaya admin",
        ],
        name_en: "Bills",
        keywords_en: &["electricity", "water", "phone"],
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
        name_en: "Household",
        keywords_en: &["rent"],
    },
    SeedCategory {
        name: "Hiburan",
        kind: "expense",
        icon: "🎮",
        keywords: &["nonton", "bioskop", "netflix", "spotify", "game", "liburan"],
        name_en: "Entertainment",
        keywords_en: &["movie"],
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
        name_en: "Health",
        keywords_en: &["doctor", "medicine", "pharmacy"],
    },
    SeedCategory {
        name: "Pendidikan",
        kind: "expense",
        icon: "📚",
        keywords: &["buku", "kursus", "sekolah", "spp", "kuliah"],
        name_en: "Education",
        keywords_en: &["book", "course", "school"],
    },
    SeedCategory {
        name: "Sosial & Donasi",
        kind: "expense",
        icon: "🤝",
        keywords: &["sedekah", "zakat", "infaq", "donasi", "kondangan", "kado"],
        name_en: "Social & Donations",
        keywords_en: &["donation", "gift"],
    },
    SeedCategory {
        name: "Lainnya",
        kind: "expense",
        icon: "📦",
        keywords: &[],
        name_en: "Other",
        keywords_en: &[],
    },
    SeedCategory {
        name: "Gaji",
        kind: "income",
        icon: "💼",
        keywords: &["gaji", "salary", "thr"],
        name_en: "Salary",
        keywords_en: &[],
    },
    SeedCategory {
        name: "Bonus",
        kind: "income",
        icon: "🎁",
        keywords: &["bonus", "insentif", "cashback"],
        name_en: "Bonus",
        keywords_en: &[],
    },
    SeedCategory {
        name: "Penjualan",
        kind: "income",
        icon: "🏷️",
        keywords: &["jual", "penjualan", "laku", "omzet"],
        name_en: "Sales",
        keywords_en: &["sale"],
    },
    SeedCategory {
        name: "Pemasukan Lain",
        kind: "income",
        icon: "💰",
        keywords: &["refund", "dikasih", "transfer masuk"],
        name_en: "Other Income",
        keywords_en: &[],
    },
];

/// Name and keywords of a seed category for an owner speaking `lang`
/// (English adds its keywords to the Indonesian ones; all stay unique).
pub fn localized(c: &SeedCategory, lang: Lang) -> (&'static str, Vec<String>) {
    let mut keywords: Vec<String> = c.keywords.iter().map(|k| k.to_string()).collect();
    match lang {
        Lang::Id => (c.name, keywords),
        Lang::En => {
            keywords.extend(c.keywords_en.iter().map(|k| k.to_string()));
            (c.name_en, keywords)
        }
    }
}

/// Membuat kantong `Tunai` (default) dan kategori default untuk `group_id`.
/// Untuk owner berbahasa Inggris, nama memakai bahasa Inggris (kantong `Cash`).
/// Dijalankan di koneksi/transaksi milik pemanggil.
pub async fn seed_group(conn: &mut PgConnection, group_id: i64, lang: Lang) -> AppResult<()> {
    let wallet = match lang {
        Lang::Id => "Tunai",
        Lang::En => "Cash",
    };
    sqlx::query(
        "INSERT INTO wallets (group_id, name, kind, aliases, is_default) \
         VALUES ($1, $2, 'cash', ARRAY['tunai','cash'], true)",
    )
    .bind(group_id)
    .bind(wallet)
    .execute(&mut *conn)
    .await?;
    for c in DEFAULT_CATEGORIES {
        let (name, keywords) = localized(c, lang);
        sqlx::query(
            "INSERT INTO categories (group_id, name, kind, icon, keywords) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(group_id)
        .bind(name)
        .bind(c.kind)
        .bind(c.icon)
        .bind(keywords)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn english_seed_keywords_unique() {
        for lang in [Lang::Id, Lang::En] {
            let mut seen = HashSet::new();
            let mut names = HashSet::new();
            for c in DEFAULT_CATEGORIES {
                let (name, kws) = localized(c, lang);
                assert!(names.insert(name), "duplicate name {name}");
                for k in kws {
                    assert!(seen.insert(k.clone()), "duplicate keyword {k} ({lang:?})");
                }
            }
        }
        let food = localized(&DEFAULT_CATEGORIES[0], Lang::En);
        assert_eq!(food.0, "Food & Drinks");
        assert!(food.1.contains(&"kopi".to_string()) && food.1.contains(&"coffee".to_string()));
    }
}
