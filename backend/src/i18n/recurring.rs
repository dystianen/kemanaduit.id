//! Bot texts for recurring transactions (`/rutin`, scheduler messages).

use chrono::{Datelike, NaiveDate};

use super::{bot, Lang};
use crate::{
    domain::{
        recurring::Recurring,
        types::{Frequency, TxKind},
    },
    util::format_rupiah,
};

fn pick(lang: Lang, id: String, en: String) -> String {
    match lang {
        Lang::Id => id,
        Lang::En => en,
    }
}

fn date(lang: Lang, d: NaiveDate) -> String {
    format!(
        "{} {}",
        d.day(),
        bot::month_short(lang, d.month0() as usize)
    )
}

const WEEKDAYS_ID: [&str; 7] = [
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];
const WEEKDAYS_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// "tiap tgl 15", "tiap Senin", "tiap 17 Agu".
pub fn schedule(lang: Lang, r: &Recurring) -> String {
    let wd = (r.day.clamp(1, 7) - 1) as usize;
    match (r.frequency, lang) {
        (Frequency::Weekly, Lang::Id) => format!("tiap {}", WEEKDAYS_ID[wd]),
        (Frequency::Weekly, Lang::En) => format!("every {}", WEEKDAYS_EN[wd]),
        (Frequency::Monthly, Lang::Id) if r.day >= 31 => "tiap akhir bulan".into(),
        (Frequency::Monthly, Lang::En) if r.day >= 31 => "every month end".into(),
        (Frequency::Monthly, Lang::Id) => format!("tiap tgl {}", r.day),
        (Frequency::Monthly, Lang::En) => format!("monthly on day {}", r.day),
        (Frequency::Yearly, _) => {
            let m = r.month.unwrap_or(1).clamp(1, 12) as usize - 1;
            let label = format!("{} {}", r.day, bot::month_short(lang, m));
            pick(lang, format!("tiap {label}"), format!("yearly on {label}"))
        }
    }
}

fn sign(kind: TxKind) -> &'static str {
    match kind {
        TxKind::Income => "+",
        TxKind::Expense => "",
    }
}

/// " · cicilan 4/12" for the next payment of an installment plan.
fn installment(lang: Lang, r: &Recurring) -> String {
    match r.installments {
        Some(n) if r.installments_paid >= n => pick(lang, " · lunas".into(), " · paid off".into()),
        Some(n) => {
            let k = r.installments_paid + 1;
            pick(
                lang,
                format!(" · cicilan {k}/{n}"),
                format!(" · installment {k}/{n}"),
            )
        }
        None => String::new(),
    }
}

fn item(lang: Lang, r: &Recurring) -> String {
    format!(
        "{} — {}{}{}",
        r.note,
        sign(r.kind),
        format_rupiah(r.amount),
        installment(lang, r)
    )
}

fn in_group(lang: Lang, group: Option<&str>) -> String {
    match group {
        Some(g) => pick(lang, format!(" ({g})"), format!(" ({g})")),
        None => String::new(),
    }
}

pub fn recorded_auto(lang: Lang, r: &Recurring, group: Option<&str>) -> String {
    pick(
        lang,
        format!(
            "🔁 Tercatat otomatis{}:\n{}",
            in_group(lang, group),
            item(lang, r)
        ),
        format!(
            "🔁 Recorded automatically{}:\n{}",
            in_group(lang, group),
            item(lang, r)
        ),
    )
}

pub fn due_today(lang: Lang, r: &Recurring, group: Option<&str>) -> String {
    pick(
        lang,
        format!(
            "🔔 Jatuh tempo hari ini{}:\n{}\nSudah dibayar? Tekan Catat (juga bisa dari dashboard).",
            in_group(lang, group),
            item(lang, r)
        ),
        format!(
            "🔔 Due today{}:\n{}\nPaid it? Tap Record (or pay it on the dashboard).",
            in_group(lang, group),
            item(lang, r)
        ),
    )
}

pub fn heads_up(lang: Lang, r: &Recurring, days: i64, group: Option<&str>) -> String {
    let when = match (lang, days) {
        (Lang::Id, 1) => "Besok".to_string(),
        (Lang::Id, n) => format!("{n} hari lagi ({})", date(lang, r.next_on)),
        (Lang::En, 1) => "Tomorrow".to_string(),
        (Lang::En, n) => format!("In {n} days ({})", date(lang, r.next_on)),
    };
    let how = match (lang, r.auto_record) {
        (Lang::Id, true) => "Akan dicatat otomatis.",
        (Lang::Id, false) => "Nanti saya ingatkan lagi di harinya.",
        (Lang::En, true) => "It will be recorded automatically.",
        (Lang::En, false) => "I'll remind you again on the day.",
    };
    format!(
        "⏰ {when}{}:\n{}\n{how}",
        in_group(lang, group),
        item(lang, r)
    )
}

pub fn btn_record(lang: Lang) -> &'static str {
    match lang {
        Lang::Id => "✅ Catat",
        Lang::En => "✅ Record",
    }
}

pub fn recorded_manual(lang: Lang, r: &Recurring, on: NaiveDate) -> String {
    pick(
        lang,
        format!("✅ Tercatat ({}):\n{}", date(lang, on), item(lang, r)),
        format!("✅ Recorded ({}):\n{}", date(lang, on), item(lang, r)),
    )
}

pub fn already_recorded(lang: Lang) -> &'static str {
    match lang {
        Lang::Id => "Sudah dicatat sebelumnya.",
        Lang::En => "Already recorded.",
    }
}

pub fn not_found(lang: Lang) -> &'static str {
    match lang {
        Lang::Id => "Transaksi rutin itu sudah tidak ada.",
        Lang::En => "That recurring transaction no longer exists.",
    }
}

pub fn usage(lang: Lang) -> String {
    pick(
        lang,
        "Transaksi rutin dicatat otomatis di tanggalnya.\n\
Tambah: /rutin netflix 54rb tgl 15\n\
/rutin gaji 8jt tgl 25\n\
/rutin futsal 50rb tiap senin\n\
/rutin kos 1,5jt akhir bulan\n\
Cicilan: /rutin kredivo 500rb tgl 5 12x (sudah jalan? tambah ke-4)\n\
Hapus: /rutin hapus netflix\n\
Atur lebih lengkap di dashboard."
            .into(),
        "Recurring transactions are recorded on their due date.\n\
Add: /recurring netflix 54k day 15\n\
/recurring salary 8m day 25\n\
/recurring futsal 50k every monday\n\
/recurring rent 1.5m month end\n\
Installments: /recurring paylater 500k day 5 12x (already started? add 4/12)\n\
Remove: /recurring delete netflix\n\
More options on the dashboard."
            .into(),
    )
}

pub fn list(lang: Lang, group: &str, items: &[Recurring]) -> String {
    if items.is_empty() {
        return format!(
            "{}\n\n{}",
            pick(
                lang,
                format!("🔁 Belum ada transaksi rutin ({group})."),
                format!("🔁 No recurring transactions yet ({group})."),
            ),
            usage(lang)
        );
    }
    let mut out = pick(
        lang,
        format!("🔁 Transaksi rutin ({group})"),
        format!("🔁 Recurring transactions ({group})"),
    );
    for r in items {
        let paused = match (r.active, lang) {
            (true, _) => "",
            (false, Lang::Id) => " · dijeda",
            (false, Lang::En) => " · paused",
        };
        let next = if r.active {
            pick(
                lang,
                format!(" · berikutnya {}", date(lang, r.next_on)),
                format!(" · next {}", date(lang, r.next_on)),
            )
        } else {
            String::new()
        };
        out.push_str(&format!(
            "\n• {}\n   {}{next}{paused}",
            item(lang, r),
            schedule(lang, r)
        ));
    }
    out.push_str(&pick(
        lang,
        "\n\nTambah: /rutin netflix 54rb tgl 15".into(),
        "\n\nAdd: /recurring netflix 54k day 15".into(),
    ));
    out
}

pub fn added(lang: Lang, r: &Recurring) -> String {
    let how = match (lang, r.auto_record) {
        (Lang::Id, true) => "dicatat otomatis",
        (Lang::Id, false) => "diingatkan",
        (Lang::En, true) => "recorded automatically",
        (Lang::En, false) => "reminded",
    };
    pick(
        lang,
        format!(
            "🔁 Disimpan: {}\n{}, {how}. Pertama: {}.",
            item(lang, r),
            schedule(lang, r),
            date(lang, r.next_on)
        ),
        format!(
            "🔁 Saved: {}\n{}, {how}. First: {}.",
            item(lang, r),
            schedule(lang, r),
            date(lang, r.next_on)
        ),
    )
}

pub fn deleted(lang: Lang, r: &Recurring) -> String {
    pick(
        lang,
        format!("🗑 Transaksi rutin dihapus: {}", r.note),
        format!("🗑 Recurring transaction removed: {}", r.note),
    )
}

pub fn no_match(lang: Lang, name: &str) -> String {
    pick(
        lang,
        format!("Tidak ada transaksi rutin bernama \"{name}\". Lihat daftarnya: /rutin"),
        format!("No recurring transaction named \"{name}\". See the list: /recurring"),
    )
}

pub fn many_match(lang: Lang, name: &str) -> String {
    pick(
        lang,
        format!("Ada beberapa transaksi rutin yang cocok dengan \"{name}\". Tulis lebih lengkap."),
        format!("More than one recurring transaction matches \"{name}\". Be more specific."),
    )
}

pub fn no_amount(lang: Lang) -> String {
    pick(
        lang,
        "Nominalnya belum ada. Contoh: /rutin netflix 54rb tgl 15".into(),
        "No amount found. Example: /recurring netflix 54k day 15".into(),
    )
}
