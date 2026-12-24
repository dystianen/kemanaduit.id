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
text_enum!(WalletKind { Cash => "cash", Bank => "bank", Ewallet => "ewallet", Other => "other" });
text_enum!(Role { Owner => "owner", Member => "member" });
text_enum!(Source { Telegram => "telegram", Web => "web" });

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
}
