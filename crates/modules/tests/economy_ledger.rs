//! Synthetic historical observations only. No keys are reserved or balances changed.
use tjarvis_modules::economy::{
    matches_ledger_change, validate_transaction, AdminOptIn, KeyCheck, KeyState, LedgerEntry,
    LedgerObservation, ProposedTransaction, TransactionBlock, WalletBalance,
};

#[test]
fn confirming_history_never_makes_the_key_reusable_by_either_member() {
    const KEY: &str = "fixture:operation *07";
    const MEMBER: &str = "member";
    // The same local identifiers and amounts are independently valid in both guilds.
    for (guild_id, other) in [("north", "south"), ("south", "north")] {
        let opt_in = Some(AdminOptIn {
            guild_id,
            confirmed: true,
        });
        let proposal = ProposedTransaction {
            guild_id,
            user_id: MEMBER,
            amount: -3,
            idempotency_key: KEY,
        };
        let wallet = |user_id, balance| WalletBalance {
            guild_id,
            user_id,
            balance,
        };
        let key = |state| KeyCheck {
            guild_id,
            idempotency_key: KEY,
            state,
        };
        let observed = |trusted_guild: &str, records: &[LedgerEntry<'_>], after: Option<i64>| {
            matches_ledger_change(
                trusted_guild,
                MEMBER,
                opt_in,
                proposal,
                Some(LedgerObservation {
                    complete_and_isolated: true,
                    before: Some(wallet(MEMBER, 9)),
                    key_before: Some(key(KeyState::Unused)),
                    after: after.map(|balance| wallet(MEMBER, balance)),
                    records,
                }),
            )
        };

        let local = [LedgerEntry {
            guild_id,
            user_id: MEMBER,
            amount: -3,
            idempotency_key: KEY,
        }];
        assert!(observed(guild_id, &local, Some(6)));
        // The proposal, opt-in, key, wallets and record still agree with each other.
        assert!(!observed(other, &local, Some(6)));
        assert!(!observed(guild_id, &local, None));
        assert!(!observed(guild_id, &[], Some(6)));
        assert!(!observed(guild_id, &local, Some(3))); // One record, twice the delta.

        // Current key evidence covers this guild across both members.
        for (user_id, balance) in [(MEMBER, 6), ("peer", 9)] {
            assert_eq!(
                validate_transaction(
                    guild_id,
                    user_id,
                    opt_in,
                    Some(wallet(user_id, balance)),
                    ProposedTransaction {
                        user_id,
                        ..proposal
                    },
                    Some(key(KeyState::Duplicate)),
                ),
                Err(TransactionBlock::DuplicateKey)
            );
        }
        assert!(observed(guild_id, &local, Some(6)));
    }
}
