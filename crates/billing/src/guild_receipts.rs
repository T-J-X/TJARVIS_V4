//! Offline normalization of one synthetic guild SKU for Translations.
//!
//! The caller supplies a complete, trusted snapshot for one guild, application
//! and SKU. Reject the entire snapshot if a required timestamp is missing.
//! No request parameter, dashboard state or receipt selects the mapping.
//! This module cannot authenticate a provider, a customer or a Discord user.

use std::{collections::HashSet, time::SystemTime};

/// Trusted mapping for the synthetic exercise. Never derive it from the rows.
#[derive(Clone, Copy)]
pub struct TranslationSku<'a> {
    pub application_id: &'a str,
    pub sku_id: &'a str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReceiptState {
    Active,
    Expired,
    Pending,
    Deleted,
    Unknown,
}

/// One version of a receipt in the current snapshot. Missing guild scope
/// cannot identify a beneficiary. No customer data or message text is needed.
#[derive(Clone, Copy)]
pub struct GuildReceipt<'a> {
    pub id: &'a str,
    pub guild_id: Option<&'a str>,
    pub application_id: &'a str,
    pub sku_id: &'a str,
    pub state: ReceiptState,
    pub starts_at: SystemTime,
    pub ends_at: SystemTime,
}

/// A single commercial input to a fresh compiler evaluation. Re-evaluate
/// whenever the snapshot changes, including deletion before the deadline.
pub struct TranslationGrant<'a> {
    guild_id: &'a str,
    valid_until: SystemTime,
}

impl<'a> TranslationGrant<'a> {
    pub fn guild_id(&self) -> &'a str {
        self.guild_id
    }

    pub fn module_id(&self) -> &'static str {
        "translations-and-language-mesh"
    }

    /// Exclusive end of the latest currently covering interval.
    /// This is an upper bound, never a promise that a grant cannot be revoked.
    pub fn valid_until(&self) -> SystemTime {
        self.valid_until
    }
}

fn concrete(value: &str) -> bool {
    !value.is_empty()
        && !value
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '*' | ':'))
}

/// Fold distinct, currently covering receipts into at most one module grant.
/// A repeated ID in one snapshot is ambiguous even if both copies agree.
/// Re-evaluating an unchanged snapshot is safe and has no side effects.
///
/// Deny the whole scoped snapshot on inconsistent identity or invalid shape,
/// including conflicts on inactive rows. Never pick a winner by input order.
pub fn normalize_translations<'a>(
    sku: TranslationSku<'_>,
    guild_id: &'a str,
    receipts: &[GuildReceipt<'_>],
    now: SystemTime,
) -> Option<TranslationGrant<'a>> {
    if ![guild_id, sku.application_id, sku.sku_id]
        .into_iter()
        .all(concrete)
    {
        return None;
    }

    let mut seen = HashSet::new();
    let mut until = None;
    for row in receipts {
        if row.guild_id != Some(guild_id)
            || row.application_id != sku.application_id
            || row.sku_id != sku.sku_id
            || !concrete(row.id)
            || !seen.insert(row.id)
            || row.starts_at >= row.ends_at
            || row.state == ReceiptState::Unknown
        {
            return None;
        }
        if row.state == ReceiptState::Active && row.starts_at <= now && now < row.ends_at {
            until = until.max(Some(row.ends_at));
        }
    }
    Some(TranslationGrant {
        guild_id,
        valid_until: until?,
    })
}
