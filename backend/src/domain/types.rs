//! Enum domain yang disimpan sebagai TEXT di database.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Error saat string tidak cocok dengan varian enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseEnumError {
    pub kind: &'static str,
    pub value: String,
}

impl fmt::Display for ParseEnumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid {}: {:?}", self.kind, self.value)
    }
}

impl std::error::Error for ParseEnumError {}

macro_rules! text_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }
        }

        impl FromStr for $name {
            type Err = ParseEnumError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($text => Ok(Self::$variant),)+
                    _ => Err(ParseEnumError {
                        kind: stringify!($name),
                        value: s.to_string(),
                    }),
                }
            }
        }
    };
}

text_enum!(TxKind { Income => "income", Expense => "expense" });
text_enum!(NotifyVia { Telegram => "telegram", Push => "push", Both => "both" });
text_enum!(WalletKind { Cash => "cash", Bank => "bank", Ewallet => "ewallet", Other => "other" });
text_enum!(Role { Owner => "owner", Member => "member" });
text_enum!(Source { Telegram => "telegram", Web => "web" });
text_enum!(Lang { Id => "id", En => "en" });
text_enum!(DebtDirection { Lent => "lent", Borrowed => "borrowed" });
text_enum!(GoalWalletMode { Earmark => "earmark", Dedicated => "dedicated" });
text_enum!(Frequency { Weekly => "weekly", Monthly => "monthly", Yearly => "yearly" });

// The enum comes from `text_enum!`, so `#[derive(Default)]` is not available.
#[allow(clippy::derivable_impls)]
impl Default for Lang {
    fn default() -> Self {
        Lang::Id
    }
}

impl Lang {
    /// Maps a BCP-47-ish tag (Telegram `language_code`, browser language):
    /// `"en"` or `"en-*"` → English, anything else (or nothing) → Indonesian.
    pub fn from_tag(tag: Option<&str>) -> Lang {
        Self::from_tag_strict(tag.unwrap_or("")).unwrap_or(Lang::Id)
    }

    /// `Some(En)` for `en`/`en-*`, `Some(Id)` for `id`/`id-*`/`in` (legacy
    /// code), otherwise `None`.
    pub fn from_tag_strict(tag: &str) -> Option<Lang> {
        let primary = tag
            .trim()
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Lang::En),
            "id" | "in" => Some(Lang::Id),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_serde() {
        assert_eq!("income".parse::<TxKind>(), Ok(TxKind::Income));
        assert_eq!(WalletKind::Ewallet.as_str(), "ewallet");
        assert!("Owner".parse::<Role>().is_err());
        assert_eq!(
            serde_json::to_string(&Source::Telegram).unwrap(),
            "\"telegram\""
        );
        assert_eq!(
            serde_json::from_str::<TxKind>("\"expense\"").unwrap(),
            TxKind::Expense
        );
    }

    #[test]
    fn lang_parse() {
        assert_eq!("id".parse::<Lang>(), Ok(Lang::Id));
        assert_eq!("en".parse::<Lang>(), Ok(Lang::En));
        assert!("EN".parse::<Lang>().is_err());
        assert!("fr".parse::<Lang>().is_err());
        assert_eq!(Lang::En.as_str(), "en");
        assert_eq!(serde_json::to_string(&Lang::Id).unwrap(), "\"id\"");
        assert_eq!(serde_json::from_str::<Lang>("\"en\"").unwrap(), Lang::En);
        assert_eq!(Lang::default(), Lang::Id);
        assert_eq!(Lang::from_tag(Some("en")), Lang::En);
        assert_eq!(Lang::from_tag(Some("en-US")), Lang::En);
        assert_eq!(Lang::from_tag(Some("EN-gb")), Lang::En);
        assert_eq!(Lang::from_tag(Some("id")), Lang::Id);
        assert_eq!(Lang::from_tag(Some("ru")), Lang::Id);
        assert_eq!(Lang::from_tag(Some("eng")), Lang::Id);
        assert_eq!(Lang::from_tag(None), Lang::Id);
    }
}

impl NotifyVia {
    /// Which channels to use: `(telegram, push)`. The preference only matters when both are
    /// available; otherwise whichever exists is used, so nobody ends up with nothing.
    pub fn channels(self, has_telegram: bool, has_push: bool) -> (bool, bool) {
        match self {
            NotifyVia::Telegram => (has_telegram, has_push && !has_telegram),
            NotifyVia::Push => (has_telegram && !has_push, has_push),
            NotifyVia::Both => (has_telegram, has_push),
        }
    }
}

#[cfg(test)]
mod notify_via_tests {
    use super::NotifyVia;

    #[test]
    fn the_preference_applies_only_when_both_channels_exist() {
        use NotifyVia::*;
        assert_eq!(Telegram.channels(true, true), (true, false));
        assert_eq!(Push.channels(true, true), (false, true));
        assert_eq!(Both.channels(true, true), (true, true));
        // Missing channel: fall back to the other one.
        assert_eq!(Telegram.channels(false, true), (false, true));
        assert_eq!(Push.channels(true, false), (true, false));
        assert_eq!(Both.channels(false, true), (false, true));
        assert_eq!(Push.channels(false, false), (false, false));
    }
}
