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
}

/// Parses `/cmd`, `/cmd@AnyBot`, with arguments for `/hapus` and `/edit`.
/// Unknown commands and missing arguments yield `None`.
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
        "saldo" => Some(Command::Saldo),
        "hari" => Some(Command::Hari),
        "minggu" => Some(Command::Minggu),
        "bulan" => Some(Command::Bulan),
        "undo" => Some(Command::Undo),
        "grup" => Some(Command::Grup),
        "gajian" => Some(Command::Gajian(
            (!args.is_empty()).then(|| args.to_string()),
        )),
        "hapus" => {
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
