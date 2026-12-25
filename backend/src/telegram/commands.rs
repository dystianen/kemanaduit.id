#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Start,
    Help,
    Dashboard,
    Saldo,
    Hari,
    Minggu,
    Bulan,
    Undo,
    Hapus(String),
    Edit(String, String),
    Grup,
    /// `/gajian` (None = show) or `/gajian <arg>` (raw argument).
    Gajian(Option<String>),
    /// `/bahasa` / `/language` (None = show the picker) or with an argument.
    Bahasa(Option<String>),
    /// `/budget` (None = list) or `/budget <category> <amount|off>`.
    Budget(Option<String>),
    /// `/pengingat` / `/reminder` (None = show) or with an argument.
    Pengingat(Option<String>),
    /// `/target` (list) or `/target <name> <amount>` (create / change target).
    Target(Option<String>),
    /// `/nabung <goal> <amount>`: deposit into a goal.
    Nabung(Option<String>),
    /// `/ambil <goal> <amount>`: withdraw from a goal.
    Ambil(Option<String>),
    /// `/hutang` (list) or `/hutang <person> <amount> [note]`: I owe someone.
    Hutang(Option<String>),
    /// `/piutang <person> <amount> [note]`: someone owes me.
    Piutang(Option<String>),
    /// `/bayar <person> [amount]`: a payment on open debts with that person.
    Bayar(Option<String>),
    /// `/transfer <amount> dari <wallet> ke <wallet> [admin <fee>]`.
    Transfer(Option<String>),
    /// `/bolehbeli <item> <price>`: can I afford this?
    BolehBeli(Option<String>),
    /// `/rutin` (list), `/rutin <item> <amount> <schedule>`, `/rutin hapus <name>`.
    Rutin(Option<String>),
    /// `/insight` (this period so far) or `/insight lalu` (last period).
    Insight(Option<String>),
    /// `/patungan <item> <amount> <names|dibagi N>`.
    Patungan(Option<String>),
    /// `/xp`: level, XP and streak.
    Xp,
    /// `/tantangan`: this week's savings challenge (or the three choices).
    Tantangan,
}

/// Parses `/cmd`, `/cmd@AnyBot`, with arguments for `/hapus` and `/edit`.
/// Indonesian and English names both work, whatever the user's language
/// (`/saldo` = `/balance`, `/hari` = `/today`, …).
/// Unknown commands and missing arguments yield `None`.
fn opt(args: &str) -> Option<String> {
    (!args.is_empty()).then(|| args.to_string())
}

pub fn parse(text: &str) -> Option<Command> {
    let text = text.trim();
    let rest = text.strip_prefix('/')?;
    let (head, args) = match rest.split_once(char::is_whitespace) {
        Some((h, a)) => (h, a.trim()),
        None => (rest, ""),
    };
    let name = head.split('@').next().unwrap_or(head).to_lowercase();
    match name.as_str() {
        "start" => Some(Command::Start),
        "help" => Some(Command::Help),
        "dashboard" => Some(Command::Dashboard),
        "saldo" | "balance" => Some(Command::Saldo),
        "hari" | "today" => Some(Command::Hari),
        "minggu" | "week" => Some(Command::Minggu),
        "bulan" | "month" => Some(Command::Bulan),
        "undo" => Some(Command::Undo),
        "grup" | "group" => Some(Command::Grup),
        "gajian" | "payday" => Some(Command::Gajian(
            (!args.is_empty()).then(|| args.to_string()),
        )),
        "bahasa" | "language" => Some(Command::Bahasa(
            (!args.is_empty()).then(|| args.to_string()),
        )),
        "budget" | "anggaran" => Some(Command::Budget(
            (!args.is_empty()).then(|| args.to_string()),
        )),
        "pengingat" | "reminder" | "reminders" => Some(Command::Pengingat(
            (!args.is_empty()).then(|| args.to_string()),
        )),
        "target" | "goal" | "goals" => Some(Command::Target(opt(args))),
        "nabung" | "save" => Some(Command::Nabung(opt(args))),
        "ambil" | "withdraw" => Some(Command::Ambil(opt(args))),
        "hutang" | "utang" | "debts" | "owe" => Some(Command::Hutang(opt(args))),
        "piutang" | "lent" => Some(Command::Piutang(opt(args))),
        "bayar" | "lunas" | "paid" => Some(Command::Bayar(opt(args))),
        "transfer" | "tf" | "pindah" => Some(Command::Transfer(opt(args))),
        "bolehbeli" | "cekbeli" | "canibuy" | "afford" => Some(Command::BolehBeli(opt(args))),
        "insight" | "insights" | "analisis" => Some(Command::Insight(opt(args))),
        "xp" | "level" | "runtutan" | "streak" => Some(Command::Xp),
        "tantangan" | "challenge" | "challenges" => Some(Command::Tantangan),
        "patungan" | "split" | "splitbill" | "bagi" => Some(Command::Patungan(opt(args))),
        "rutin" | "langganan" | "tagihan" | "recurring" | "bills" => {
            Some(Command::Rutin(opt(args)))
        }
        "hapus" | "delete" => {
            let id = args.split_whitespace().next()?;
            Some(Command::Hapus(id.to_string()))
        }
        "edit" => {
            let (id, rest) = args.split_once(char::is_whitespace)?;
            let rest = rest.trim();
            if rest.is_empty() {
                return None;
            }
            Some(Command::Edit(id.to_string(), rest.to_string()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_edit_with_bot_suffix() {
        assert_eq!(
            parse("/edit@CashBot k3d9a 30rb"),
            Some(Command::Edit("k3d9a".into(), "30rb".into()))
        );
    }

    #[test]
    fn parses_gajian() {
        assert_eq!(parse("/gajian"), Some(Command::Gajian(None)));
        assert_eq!(
            parse("/gajian@CashBot 25"),
            Some(Command::Gajian(Some("25".into())))
        );
        assert_eq!(
            parse("/gajian akhir bulan"),
            Some(Command::Gajian(Some("akhir bulan".into())))
        );
    }

    #[test]
    fn english_aliases() {
        assert_eq!(parse("/balance"), Some(Command::Saldo));
        assert_eq!(parse("/today"), Some(Command::Hari));
        assert_eq!(parse("/week"), Some(Command::Minggu));
        assert_eq!(parse("/month@CashBot"), Some(Command::Bulan));
        assert_eq!(parse("/group"), Some(Command::Grup));
        assert_eq!(parse("/delete k3d9a"), Some(Command::Hapus("k3d9a".into())));
        assert_eq!(
            parse("/payday end"),
            Some(Command::Gajian(Some("end".into())))
        );
        assert_eq!(parse("/delete"), None);
    }

    #[test]
    fn parses_language() {
        assert_eq!(parse("/bahasa"), Some(Command::Bahasa(None)));
        assert_eq!(parse("/language"), Some(Command::Bahasa(None)));
        assert_eq!(
            parse("/bahasa en"),
            Some(Command::Bahasa(Some("en".into())))
        );
        assert_eq!(
            parse("/Language@CashBot id"),
            Some(Command::Bahasa(Some("id".into())))
        );
    }

    #[test]
    fn parses_budget_and_reminder() {
        assert_eq!(parse("/budget"), Some(Command::Budget(None)));
        assert_eq!(
            parse("/budget makan 2jt"),
            Some(Command::Budget(Some("makan 2jt".into())))
        );
        assert_eq!(parse("/pengingat"), Some(Command::Pengingat(None)));
        assert_eq!(
            parse("/reminder@CashBot off"),
            Some(Command::Pengingat(Some("off".into())))
        );
    }

    #[test]
    fn missing_args_is_none() {
        assert_eq!(parse("/hapus"), None);
        assert_eq!(parse("/edit k3d9a"), None);
        assert_eq!(parse("/edit"), None);
    }

    #[test]
    fn simple_and_unknown() {
        assert_eq!(parse("/start"), Some(Command::Start));
        assert_eq!(parse("/Saldo@X"), Some(Command::Saldo));
        assert_eq!(parse("/hapus k3d9a"), Some(Command::Hapus("k3d9a".into())));
        assert_eq!(parse("/wat"), None);
        assert_eq!(parse("kopi 18rb"), None);
    }
}
