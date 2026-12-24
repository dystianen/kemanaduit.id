//! Parsing nominal uang gaya Indonesia ("25rb", "1,5jt", "Rp25.000"), plus
//! English suffixes ("25k", "5m", "1.5 million", "45 thousand").

use std::sync::LazyLock;

use regex::{Captures, Regex};

const MAX_AMOUNT: i128 = crate::domain::transactions::MAX_AMOUNT as i128;

static AMOUNT_RE: LazyLock<Regex> = LazyLock::new(|| {
    // Regex statis: aman untuk di-unwrap.
    #[allow(clippy::unwrap_used)]
    Regex::new(r"(?i)(rp\.?\s*)?(\d+(?:[.,]\d+)*)\s*(rb|ribu|k|thousand|jt|juta|million|mil|m)?\b")
        .unwrap()
});

fn is_sep(c: char) -> bool {
    c == '.' || c == ','
}

/// `^\d{1,3}([.,]\d{3})+$`
fn is_thousands_grouped(s: &str) -> bool {
    let mut groups = s.split(is_sep);
    let Some(first) = groups.next() else {
        return false;
    };
    if first.is_empty() || first.len() > 3 || !first.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut count = 0;
    for g in groups {
        if g.len() != 3 || !g.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }
    count > 0
}

fn digits_only(s: &str) -> Option<i128> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn strip_seps(s: &str) -> String {
    s.chars().filter(|c| !is_sep(*c)).collect()
}

fn in_range(v: i128) -> Option<i64> {
    if v <= 0 || v > MAX_AMOUNT {
        None
    } else {
        i64::try_from(v).ok()
    }
}

/// Hitung nilai dari string angka (dengan pemisah) dan suffix opsional.
fn compute(num: &str, suffix: Option<&str>) -> Option<i64> {
    let value = match suffix.map(str::to_ascii_lowercase).as_deref() {
        Some(sfx) => {
            let mult: i128 = match sfx {
                "rb" | "ribu" | "k" | "thousand" => 1_000,
                "jt" | "juta" | "m" | "mil" | "million" => 1_000_000,
                _ => return None,
            };
            let sep_count = num.chars().filter(|c| is_sep(*c)).count();
            if sep_count == 1 {
                // Satu pemisah = desimal. Aritmetika bilangan bulat, dibulatkan ke atas pada .5.
                let (int_part, frac_part) = num.split_once(is_sep)?;
                let int = digits_only(int_part)?;
                let frac = digits_only(frac_part)?;
                let frac_len = u32::try_from(frac_part.len()).ok()?;
                let scale = 10i128.checked_pow(frac_len)?;
                let scaled = int.checked_mul(scale)?.checked_add(frac)?;
                let total = scaled.checked_mul(mult)?;
                total.checked_add(scale / 2)? / scale
            } else {
                digits_only(&strip_seps(num))?.checked_mul(mult)?
            }
        }
        None => {
            if is_thousands_grouped(num) {
                digits_only(&strip_seps(num))?
            } else if let Some((head, cents)) = num.rsplit_once(',') {
                // Akhiran ,\d{1,2} dibuang sebagai sen.
                if !(1..=2).contains(&cents.len()) {
                    return None;
                }
                if is_thousands_grouped(head) {
                    digits_only(&strip_seps(head))?
                } else {
                    digits_only(head)?
                }
            } else {
                digits_only(num)?
            }
        }
    };
    in_range(value)
}

fn caps_value(caps: &Captures) -> Option<i64> {
    compute(caps.get(2)?.as_str(), caps.get(3).map(|m| m.as_str()))
}

/// Parse satu token angka, mis. `"1,5jt"` atau `"rp25.000"`.
pub fn parse_amount_token(token: &str) -> Option<i64> {
    let token = token.trim();
    let caps = AMOUNT_RE.captures(token)?;
    let whole = caps.get(0)?;
    if whole.start() != 0 || whole.end() != token.len() {
        return None;
    }
    caps_value(&caps)
}

/// Ambil nominal dari satu baris. Mengembalikan nominal dan sisa teks
/// (span nominal dibuang, spasi dirapikan, huruf besar/kecil dipertahankan).
pub fn extract_amount(line: &str) -> Option<(i64, String)> {
    struct Candidate {
        value: i64,
        start: usize,
        end: usize,
        strong: bool,
    }

    let mut candidates = Vec::new();
    for caps in AMOUNT_RE.captures_iter(line) {
        let (Some(whole), Some(num)) = (caps.get(0), caps.get(2)) else {
            continue;
        };
        let Some(value) = caps_value(&caps) else {
            continue;
        };
        let mut start = whole.start();
        let mut has_prefix = caps.get(1).is_some();
        // "warp 5rb": "rp" di tengah kata bukan prefix rupiah.
        if has_prefix
            && line[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric())
        {
            has_prefix = false;
            start = num.start();
        }
        candidates.push(Candidate {
            value,
            start,
            end: whole.end(),
            strong: has_prefix || caps.get(3).is_some(),
        });
    }

    let chosen = candidates
        .iter()
        .rev()
        .find(|c| c.strong)
        .or_else(|| candidates.last())?;

    let rest = format!("{} {}", &line[..chosen.start], &line[chosen.end..]);
    let rest = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    Some((chosen.value, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amount_cases() {
        let cases = [
            ("25rb", Some(25_000)),
            ("25 ribu", Some(25_000)),
            ("25k", Some(25_000)),
            ("1,5jt", Some(1_500_000)),
            ("1.5 juta", Some(1_500_000)),
            ("2jt", Some(2_000_000)),
            ("Rp25.000", Some(25_000)),
            ("rp 25.000,00", Some(25_000)),
            ("25000", Some(25_000)),
            ("1.250.000", Some(1_250_000)),
            ("0", None),
            ("abc", None),
            ("1.250.000rb", Some(1_250_000_000)),
            ("2.000.000.000.000", None),
            ("1,5", Some(1)),
        ];
        for (inp, exp) in cases {
            assert_eq!(parse_amount_token(inp), exp, "{inp}");
        }
    }

    #[test]
    fn extract_cases() {
        assert_eq!(
            extract_amount("makan siang 25 ribu"),
            Some((25_000, "makan siang".into()))
        );
        assert_eq!(
            extract_amount("beli 2 kopi 36rb"),
            Some((36_000, "beli 2 kopi".into()))
        );
        assert_eq!(
            extract_amount("kopi 2 gelas 36000"),
            Some((36_000, "kopi 2 gelas".into()))
        );
        assert_eq!(extract_amount("25 kopi"), Some((25, "kopi".into())));
        assert_eq!(extract_amount("makan siang"), None);
    }

    #[test]
    fn extract_prefix_and_case() {
        assert_eq!(
            extract_amount("Bayar Listrik Rp 150.000 bulan ini"),
            Some((150_000, "Bayar Listrik bulan ini".into()))
        );
        assert_eq!(
            extract_amount("jual lemari 1,5jt"),
            Some((1_500_000, "jual lemari".into()))
        );
        assert_eq!(extract_amount("warp 5rb"), Some((5_000, "warp".into())));
        assert_eq!(extract_amount("kopi Rp5000"), Some((5_000, "kopi".into())));
    }

    #[test]
    fn english_suffixes() {
        let cases = [
            ("25k", Some(25_000)),
            ("5m", Some(5_000_000)),
            ("1.5m", Some(1_500_000)),
            ("2 mil", Some(2_000_000)),
            ("1.5 million", Some(1_500_000)),
            ("45 thousand", Some(45_000)),
            ("3M", Some(3_000_000)),
        ];
        for (inp, exp) in cases {
            assert_eq!(parse_amount_token(inp), exp, "{inp}");
        }
        assert_eq!(
            extract_amount("lunch 45 thousand"),
            Some((45_000, "lunch".into()))
        );
        // "m" only counts as a suffix at a word boundary.
        assert_eq!(
            extract_amount("25 menit 5rb"),
            Some((5_000, "25 menit".into()))
        );
        assert_eq!(
            extract_amount("+5m salary"),
            Some((5_000_000, "+ salary".into()))
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            parse_amount_token("17014118346046923173168730371588.4105k"),
            None
        );
        assert_eq!(parse_amount_token("1,25rb"), Some(1_250));
        assert_eq!(parse_amount_token("1,5"), Some(1));
        assert_eq!(parse_amount_token("1.5"), None);
        assert_eq!(extract_amount("2rb 3rb"), Some((3_000, "2rb".into())));
        assert_eq!(
            extract_amount("kopi 36000 0"),
            Some((36_000, "kopi 0".into()))
        );
    }
}
