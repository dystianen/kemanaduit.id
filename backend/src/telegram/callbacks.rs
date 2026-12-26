use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Callback {
    TxDelete(i64),
    TxPickCategory(i64),
    TxSetCategory(i64, i64),
    /// `tw:tx`: show the wallets to move the transaction to.
    TxPickWallet(i64),
    /// `tx:tx:wallet`: move the transaction to that wallet.
    TxSetWallet(i64, i64),
    PromptCategory(i64, i64),
    LearnKeyword(i64, bool),
    SetGroup(i64),
    /// `lg:id` / `lg:en`: switch the bot language.
    SetLang(Lang),
    /// `rr:id:yyyymmdd`: record a due recurring item for that date.
    RecurringRecord(i64, i64),
    /// `ch:n`: pick this week's challenge number n (0-based).
    ChallengePick(i64),
}

impl Callback {
    pub fn encode(&self) -> String {
        match self {
            Callback::TxDelete(t) => format!("td:{t}"),
            Callback::TxPickCategory(t) => format!("tc:{t}"),
            Callback::TxSetCategory(t, c) => format!("ts:{t}:{c}"),
            Callback::TxPickWallet(t) => format!("tw:{t}"),
            Callback::TxSetWallet(t, w) => format!("tx:{t}:{w}"),
            Callback::PromptCategory(p, c) => format!("pc:{p}:{c}"),
            Callback::LearnKeyword(p, yes) => format!("kw:{p}:{}", u8::from(*yes)),
            Callback::SetGroup(g) => format!("g:{g}"),
            Callback::SetLang(l) => format!("lg:{}", l.as_str()),
            Callback::RecurringRecord(id, d) => format!("rr:{id}:{d}"),
            Callback::ChallengePick(i) => format!("ch:{i}"),
        }
    }

    pub fn decode(s: &str) -> Option<Callback> {
        let mut parts = s.split(':');
        let tag = parts.next()?;
        if tag == "lg" {
            let lang = parts.next()?.parse::<Lang>().ok()?;
            return parts.next().is_none().then_some(Callback::SetLang(lang));
        }
        let mut num = || parts.next()?.parse::<i64>().ok();
        let cb = match tag {
            "td" => Callback::TxDelete(num()?),
            "tc" => Callback::TxPickCategory(num()?),
            "ts" => Callback::TxSetCategory(num()?, num()?),
            "tw" => Callback::TxPickWallet(num()?),
            "tx" => Callback::TxSetWallet(num()?, num()?),
            "pc" => Callback::PromptCategory(num()?, num()?),
            "kw" => {
                let p = num()?;
                match num()? {
                    1 => Callback::LearnKeyword(p, true),
                    0 => Callback::LearnKeyword(p, false),
                    _ => return None,
                }
            }
            "g" => Callback::SetGroup(num()?),
            "rr" => Callback::RecurringRecord(num()?, num()?),
            "ch" => Callback::ChallengePick(num()?),
            _ => return None,
        };
        parts.next().is_none().then_some(cb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_all_variants() {
        let all = [
            Callback::TxDelete(1),
            Callback::TxPickCategory(22),
            Callback::TxSetCategory(3, 4),
            Callback::TxPickWallet(i64::MAX),
            Callback::TxSetWallet(i64::MAX, i64::MAX),
            Callback::PromptCategory(5, 6),
            Callback::LearnKeyword(7, true),
            Callback::LearnKeyword(8, false),
            Callback::SetGroup(i64::MAX),
            Callback::SetLang(Lang::Id),
            Callback::SetLang(Lang::En),
            Callback::RecurringRecord(i64::MAX, 20261225),
            Callback::ChallengePick(2),
        ];
        for c in all {
            assert_eq!(Callback::decode(&c.encode()), Some(c));
            assert!(c.encode().len() <= 64);
        }
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(Callback::decode("td"), None);
        assert_eq!(Callback::decode("td:x"), None);
        assert_eq!(Callback::decode("td:1:2"), None);
        assert_eq!(Callback::decode("kw:1:2"), None);
        assert_eq!(Callback::decode("zz:1"), None);
        assert_eq!(Callback::decode("lg:fr"), None);
        assert_eq!(Callback::decode("lg"), None);
        assert_eq!(Callback::decode("lg:en:1"), None);
        assert_eq!(Callback::decode("lg:en"), Some(Callback::SetLang(Lang::En)));
    }
}
