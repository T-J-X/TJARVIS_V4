//! Offline validation of one proposed change to simulated server currency.
//! No wallet writes, key reservations or authority to issue rewards.

/// Current administrator opt-in for this guild's economy.
#[derive(Clone, Copy)]
pub struct AdminOptIn<'a> {
    pub guild_id: &'a str,
    pub confirmed: bool,
}

/// Independently read from the current wallet.
#[derive(Clone, Copy)]
pub struct WalletBalance<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub balance: i64,
}

/// Trusted projection of the proposed transaction. Keep the original opaque
/// key across retries, independently of gateway sequence numbers.
#[derive(Clone, Copy)]
pub struct ProposedTransaction<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub amount: i64,
    pub idempotency_key: &'a str,
}

#[derive(Clone, Copy)]
pub enum KeyState {
    Unused,
    Duplicate,
    Unknown,
}

/// An independent lookup across all users in the guild, matching the
/// uniqueness constraint on (guild_id, idempotency_key).
#[derive(Clone, Copy)]
pub struct KeyCheck<'a> {
    pub guild_id: &'a str,
    pub idempotency_key: &'a str,
    pub state: KeyState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionBlock {
    InvalidIdentifier,
    ScopeMismatch,
    OptInRequired,
    WalletUnavailable,
    InvalidKey,
    KeyUnknown,
    DuplicateKey,
    NegativeBalance,
    BalanceOverflow,
}

/// The caller establishes the trusted scope, access, permitted activity and
/// applicable limits. Pass `None` for stale, ambiguous or missing evidence.
///
/// Success only checks these inputs. The caller must still atomically compare
/// the current wallet, record the unique transaction and apply the change.
pub fn validate_transaction(
    trusted_guild_id: &str,
    trusted_user_id: &str,
    opt_in: Option<AdminOptIn<'_>>,
    wallet: Option<WalletBalance<'_>>,
    transaction: ProposedTransaction<'_>,
    key_check: Option<KeyCheck<'_>>,
) -> Result<(), TransactionBlock> {
    use TransactionBlock::*;

    if ![trusted_guild_id, trusted_user_id]
        .into_iter()
        .all(|id| id != "*" && crate::valid_key_segment(id))
    {
        return Err(InvalidIdentifier);
    }
    let opt_in = opt_in.ok_or(OptInRequired)?;
    if opt_in.guild_id != trusted_guild_id
        || transaction.guild_id != trusted_guild_id
        || transaction.user_id != trusted_user_id
    {
        return Err(ScopeMismatch);
    }
    if !opt_in.confirmed {
        return Err(OptInRequired);
    }
    let wallet = wallet.ok_or(WalletUnavailable)?;
    if wallet.guild_id != trusted_guild_id || wallet.user_id != trusted_user_id {
        return Err(ScopeMismatch);
    }

    let key = transaction.idempotency_key;
    // The entire opaque key must identify one operation. Do not parse its contents.
    if key.is_empty() || key == "*" || key.trim() != key || key.chars().any(char::is_control) {
        return Err(InvalidKey);
    }
    let check = key_check.ok_or(KeyUnknown)?;
    if check.guild_id != trusted_guild_id || check.idempotency_key != key {
        return Err(ScopeMismatch);
    }
    match check.state {
        KeyState::Unused => {}
        KeyState::Duplicate => return Err(DuplicateKey),
        KeyState::Unknown => return Err(KeyUnknown),
    }

    if wallet.balance < 0 {
        return Err(NegativeBalance);
    }
    let next = wallet
        .balance
        .checked_add(transaction.amount)
        .ok_or(BalanceOverflow)?;
    if next < 0 {
        return Err(NegativeBalance);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{TransactionBlock::*, *};

    const GUILD: &str = "guild-A";
    const USER: &str = "user-X";
    const OPT_IN: AdminOptIn<'static> = AdminOptIn {
        guild_id: GUILD,
        confirmed: true,
    };
    const WALLET: WalletBalance<'static> = WalletBalance {
        guild_id: GUILD,
        user_id: USER,
        balance: 12,
    };
    const TX: ProposedTransaction<'static> = ProposedTransaction {
        guild_id: GUILD,
        user_id: USER,
        amount: -7,
        idempotency_key: "Opaque:sample 007",
    };
    const CHECK: KeyCheck<'static> = KeyCheck {
        guild_id: GUILD,
        idempotency_key: TX.idempotency_key,
        state: KeyState::Unused,
    };

    fn check(
        wallet: WalletBalance<'_>,
        transaction: ProposedTransaction<'_>,
        key: Option<KeyCheck<'_>>,
    ) -> Result<(), TransactionBlock> {
        validate_transaction(GUILD, USER, Some(OPT_IN), Some(wallet), transaction, key)
    }

    #[test]
    fn checks_both_balance_bounds_without_negating_the_amount() {
        for (balance, amount, expected) in [
            (12, -12, Ok(())),
            (0, i64::MAX, Ok(())),
            (i64::MAX, 1, Err(BalanceOverflow)),
            (i64::MAX, i64::MIN, Err(NegativeBalance)),
            (12, -13, Err(NegativeBalance)),
            (-1, 10, Err(NegativeBalance)),
        ] {
            let wallet = WalletBalance { balance, ..WALLET };
            let transaction = ProposedTransaction { amount, ..TX };
            assert_eq!(check(wallet, transaction, Some(CHECK)), expected);
        }
    }

    #[test]
    fn requires_confirmed_guild_opt_in_and_a_current_wallet() {
        let disabled = AdminOptIn {
            confirmed: false,
            ..OPT_IN
        };
        for opt_in in [None, Some(disabled)] {
            assert_eq!(
                validate_transaction(GUILD, USER, opt_in, Some(WALLET), TX, Some(CHECK)),
                Err(OptInRequired)
            );
        }
        let foreign = AdminOptIn {
            guild_id: "guild-B",
            ..OPT_IN
        };
        assert_eq!(
            validate_transaction(GUILD, USER, Some(foreign), Some(WALLET), TX, Some(CHECK)),
            Err(ScopeMismatch)
        );
        assert_eq!(
            validate_transaction(GUILD, USER, Some(OPT_IN), None, TX, Some(CHECK)),
            Err(WalletUnavailable)
        );
    }

    #[test]
    fn binds_both_records_to_independent_concrete_identifiers() {
        for bad in ["", "*", "a:b", "a b", "a\n"] {
            for (guild, user) in [(bad, USER), (GUILD, bad)] {
                assert_eq!(
                    validate_transaction(guild, user, Some(OPT_IN), Some(WALLET), TX, Some(CHECK)),
                    Err(InvalidIdentifier)
                );
            }
        }
        for (guild_id, user_id) in [("guild-a", USER), (GUILD, "user-x")] {
            let wallet = WalletBalance {
                guild_id,
                user_id,
                ..WALLET
            };
            let transaction = ProposedTransaction {
                guild_id,
                user_id,
                ..TX
            };
            assert_eq!(check(wallet, TX, Some(CHECK)), Err(ScopeMismatch));
            assert_eq!(check(WALLET, transaction, Some(CHECK)), Err(ScopeMismatch));
            assert_eq!(check(wallet, transaction, Some(CHECK)), Err(ScopeMismatch));
        }
    }

    #[test]
    fn requires_current_evidence_for_the_exact_opaque_key() {
        assert_eq!(check(WALLET, TX, None), Err(KeyUnknown));
        let unknown = KeyCheck {
            state: KeyState::Unknown,
            ..CHECK
        };
        assert_eq!(check(WALLET, TX, Some(unknown)), Err(KeyUnknown));
        for idempotency_key in ["", "*", " ", " abc", "abc ", "a\0b", "a\nb"] {
            let transaction = ProposedTransaction {
                idempotency_key,
                ..TX
            };
            let key = KeyCheck {
                idempotency_key,
                ..CHECK
            };
            assert_eq!(check(WALLET, transaction, Some(key)), Err(InvalidKey));
        }
        let idempotency_key = "Opaque:sample *007";
        let transaction = ProposedTransaction {
            idempotency_key,
            ..TX
        };
        let key = KeyCheck {
            idempotency_key,
            ..CHECK
        };
        assert_eq!(check(WALLET, transaction, Some(key)), Ok(()));
        for idempotency_key in ["opaque:sample 007", "Opaque:sample 7"] {
            let key = KeyCheck {
                idempotency_key,
                ..CHECK
            };
            assert_eq!(check(WALLET, TX, Some(key)), Err(ScopeMismatch));
        }
    }

    #[test]
    fn duplicate_evidence_applies_to_every_user_in_only_the_checked_guild() {
        let duplicate = KeyCheck {
            state: KeyState::Duplicate,
            ..CHECK
        };
        assert_eq!(check(WALLET, TX, Some(CHECK)), Ok(()));
        assert_eq!(check(WALLET, TX, Some(duplicate)), Err(DuplicateKey));
        let user_id = "user-Y";
        let wallet = WalletBalance { user_id, ..WALLET };
        let transaction = ProposedTransaction { user_id, ..TX };
        assert_eq!(
            validate_transaction(
                GUILD,
                user_id,
                Some(OPT_IN),
                Some(wallet),
                transaction,
                Some(duplicate)
            ),
            Err(DuplicateKey)
        );

        let guild_id = "guild-B";
        let key = KeyCheck { guild_id, ..CHECK };
        assert_eq!(check(WALLET, TX, Some(key)), Err(ScopeMismatch));
        let opt_in = AdminOptIn { guild_id, ..OPT_IN };
        let wallet = WalletBalance { guild_id, ..WALLET };
        let transaction = ProposedTransaction { guild_id, ..TX };
        assert_eq!(
            validate_transaction(
                guild_id,
                USER,
                Some(opt_in),
                Some(wallet),
                transaction,
                Some(key)
            ),
            Ok(())
        );
    }
}
