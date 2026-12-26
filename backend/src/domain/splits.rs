//! Split bills (patungan): one person pays, the others owe their share.
//! The payer's own share is recorded as an expense; every other share
//! becomes a receivable (piutang) in the same group, so it can be settled
//! later with a debt payment.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{
    debts::{self, Debt, DebtInput, MAX_PERSON_CHARS},
    transactions::{self, check_category, check_wallet, validate_amount, NewTx, TxView},
    types::{DebtDirection, Source, TxKind},
};
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::{Lang, Msg},
};

pub const MAX_PEOPLE: usize = 20;

#[derive(Debug, Clone, Deserialize)]
pub struct SplitPerson {
    pub name: String,
    /// A fixed share; `None` = an equal part of what is left.
    #[serde(default)]
    pub amount: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SplitInput {
    pub note: String,
    pub amount: i64,
    #[serde(default)]
    pub category_id: Option<i64>,
    #[serde(default)]
    pub wallet_id: Option<i64>,
    pub occurred_on: NaiveDate,
    /// The payer takes a share too (default). `false`: the payer only fronted the money.
    #[serde(default = "yes")]
    pub include_me: bool,
    pub people: Vec<SplitPerson>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
pub struct SplitResult {
    /// The payer's share as an expense; `None` when it is 0.
    pub transaction: Option<TxView>,
    pub my_share: i64,
    pub debts: Vec<Debt>,
}

/// Splits `total`: fixed shares first, the rest equally over the people
/// without one (and the payer when `include_me`). Rounding leftovers go to
/// the payer, or to the first equal sharer when the payer is not included.
/// Returns (payer's share, each person's share).
pub fn shares(total: i64, include_me: bool, fixed: &[Option<i64>]) -> AppResult<(i64, Vec<i64>)> {
    let bad = || AppError::Validation(Msg::SplitAmounts);
    if fixed.is_empty() {
        return Err(AppError::Validation(Msg::SplitPeople));
    }
    let fixed_sum =
        fixed.iter().flatten().try_fold(
            0i64,
            |acc, v| {
                if *v <= 0 {
                    None
                } else {
                    acc.checked_add(*v)
                }
            },
        );
    let fixed_sum = fixed_sum.ok_or_else(bad)?;
    if fixed_sum > total {
        return Err(bad());
    }
    let rest = total - fixed_sum;
    let open = fixed.iter().filter(|v| v.is_none()).count() as i64 + i64::from(include_me);
    if open == 0 {
        // Everyone has a fixed share: they must add up to the total.
        return if rest == 0 {
            Ok((0, fixed.iter().map(|v| v.unwrap_or(0)).collect()))
        } else {
            Err(bad())
        };
    }
    let each = rest / open;
    let leftover = rest - each * open;
    let mut out: Vec<i64> = fixed.iter().map(|v| v.unwrap_or(each)).collect();
    let mut mine = if include_me { each } else { 0 };
    if include_me {
        mine += leftover;
    } else if let Some(i) = fixed.iter().position(Option::is_none) {
        out[i] += leftover;
    }
    if out.iter().any(|v| *v <= 0) {
        return Err(bad());
    }
    Ok((mine, out))
}

pub async fn create(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    user_id: i64,
    lang: Lang,
    input: SplitInput,
) -> AppResult<SplitResult> {
    validate_amount(input.amount)?;
    if input.people.is_empty() || input.people.len() > MAX_PEOPLE {
        return Err(AppError::Validation(Msg::SplitPeople));
    }
    let names: Vec<String> = input
        .people
        .iter()
        .map(|p| p.name.trim().to_string())
        .collect();
    if names
        .iter()
        .any(|n| n.is_empty() || n.chars().count() > MAX_PERSON_CHARS)
    {
        return Err(AppError::Validation(Msg::PersonLength));
    }
    let note = input.note.trim().to_string();
    let fixed: Vec<Option<i64>> = input.people.iter().map(|p| p.amount).collect();
    let (mine, each) = shares(input.amount, input.include_me, &fixed)?;
    {
        let mut conn = pool.acquire().await?;
        if let Some(c) = input.category_id {
            check_category(&mut conn, gid, c, TxKind::Expense).await?;
        }
        if let Some(w) = input.wallet_id {
            check_wallet(&mut conn, gid, w).await?;
        }
    }
    let transaction = if mine > 0 {
        Some(
            transactions::create(
                pool,
                crypto,
                gid,
                NewTx {
                    kind: TxKind::Expense,
                    amount: mine,
                    category_id: input.category_id,
                    wallet_id: input.wallet_id,
                    note: note.clone(),
                    occurred_on: input.occurred_on,
                    source: Source::Web,
                    created_by: user_id,
                },
            )
            .await?,
        )
    } else {
        None
    };
    let debt_note = crate::i18n::splits::debt_note(lang, &note);
    let actor = debts::Actor {
        user_id,
        lang,
        source: Source::Web,
        today: input.occurred_on,
    };
    let mut debts_out = Vec::with_capacity(names.len());
    for (name, amount) in names.into_iter().zip(each) {
        debts_out.push(
            debts::create(
                pool,
                crypto,
                gid,
                &actor,
                DebtInput {
                    direction: DebtDirection::Lent,
                    person: name,
                    amount,
                    note: debt_note.clone(),
                    due_on: None,
                    wallet_id: None,
                },
            )
            .await?,
        );
    }
    Ok(SplitResult {
        transaction,
        my_share: mine,
        debts: debts_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_split_with_me() {
        assert_eq!(
            shares(300_000, true, &[None, None]).unwrap(),
            (100_000, vec![100_000, 100_000])
        );
        // Leftover rupiah stay with the payer.
        assert_eq!(
            shares(100_000, true, &[None, None]).unwrap(),
            (33_334, vec![33_333, 33_333])
        );
    }

    #[test]
    fn fixed_shares_and_without_me() {
        assert_eq!(
            shares(300_000, true, &[Some(150_000), None]).unwrap(),
            (75_000, vec![150_000, 75_000])
        );
        assert_eq!(
            shares(100_000, false, &[None, None, None]).unwrap(),
            (0, vec![33_334, 33_333, 33_333])
        );
        assert_eq!(
            shares(90_000, false, &[Some(40_000), Some(50_000)]).unwrap(),
            (0, vec![40_000, 50_000])
        );
        assert!(shares(90_000, false, &[Some(40_000), Some(40_000)]).is_err());
        assert!(shares(90_000, true, &[Some(100_000)]).is_err());
        assert!(shares(90_000, true, &[]).is_err());
        assert!(shares(1, true, &[None, None]).is_err());
    }
}
