//! Private, offline consistency check for one target's case and infraction links.
//! Only the identities in the flagship moderation schema are compared. The
//! result cannot establish active status, points, expiry or escalation.

use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Clone, Copy)]
pub struct CaseIdentity<'a> {
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub case_id: &'a str,
    pub case_number: i64,
}

#[derive(Clone, Copy)]
pub struct InfractionIdentity<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub infraction_id: &'a str,
    /// Only a confirmed null reference is unlinked. Never convert a missing
    /// field or failed case lookup into a null reference.
    pub case_id: Option<&'a str>,
}

/// Both projections must describe the same complete read for this target.
/// Omit reasons, message content and staff identities.
#[derive(Clone, Copy)]
pub struct CaseSnapshot<'a> {
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub current_and_complete: bool,
    pub cases: &'a [CaseIdentity<'a>],
    pub infractions: &'a [InfractionIdentity<'a>],
}

/// Sensitive even without identifiers. Keep the counts private.
#[derive(PartialEq, Eq)]
pub struct CaseLinkSummary {
    pub cases: usize,
    pub cases_with_infractions: usize,
    pub linked_infractions: usize,
    pub unlinked_infractions: usize,
}

impl fmt::Debug for CaseLinkSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CaseLinkSummary([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    id != "*" && crate::valid_key_segment(id)
}

/// The caller verifies access and supplies an independently scoped, bounded
/// snapshot. Return no counts for missing, partial or contradictory evidence.
/// Exact repeats of the same projected identity count once within this read.
/// This cannot verify uniqueness outside the supplied rows or suppress writes.
pub fn review_case_links(
    trusted_guild_id: &str,
    target_user_id: &str,
    snapshot: Option<CaseSnapshot<'_>>,
) -> Option<CaseLinkSummary> {
    let snapshot = snapshot?;
    if !snapshot.current_and_complete
        || !concrete(trusted_guild_id)
        || !concrete(target_user_id)
        || snapshot.guild_id != trusted_guild_id
        || snapshot.target_user_id != target_user_id
    {
        return None;
    }

    // A case ID identifies one row. The case number is unique within its guild.
    let mut cases = HashMap::new();
    let mut numbers = HashSet::new();
    for row in snapshot.cases {
        if row.guild_id != trusted_guild_id
            || row.target_user_id != target_user_id
            || !concrete(row.case_id)
        {
            return None;
        }
        if let Some(previous) = cases.insert(row.case_id, row.case_number) {
            if previous != row.case_number {
                return None;
            }
        } else if !numbers.insert(row.case_number) {
            return None;
        }
    }

    // A non-null reference must resolve by ID, never by display number.
    // Two distinct infractions can point to the same case.
    let mut links = HashMap::new();
    for row in snapshot.infractions {
        if row.guild_id != trusted_guild_id
            || row.user_id != target_user_id
            || !concrete(row.infraction_id)
            || row.case_id.is_some_and(|id| !cases.contains_key(id))
        {
            return None;
        }
        if links
            .insert(row.infraction_id, row.case_id)
            .is_some_and(|previous| previous != row.case_id)
        {
            return None;
        }
    }

    let mut linked_cases = HashSet::new();
    let mut linked_infractions = 0;
    for &case_id in links.values().flatten() {
        linked_cases.insert(case_id);
        linked_infractions += 1;
    }
    Some(CaseLinkSummary {
        cases: cases.len(),
        cases_with_infractions: linked_cases.len(),
        linked_infractions,
        unlinked_infractions: links.len() - linked_infractions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: CaseIdentity<'static> = CaseIdentity {
        guild_id: "guild-A",
        target_user_id: "target-A",
        case_id: "case-X",
        case_number: 17,
    };
    const SECOND: CaseIdentity<'static> = CaseIdentity {
        case_id: "case-Y",
        case_number: 18,
        ..FIRST
    };
    const LINK: InfractionIdentity<'static> = InfractionIdentity {
        guild_id: "guild-A",
        user_id: "target-A",
        infraction_id: "infraction-X",
        case_id: Some("case-X"),
    };
    const UNLINKED: InfractionIdentity<'static> = InfractionIdentity {
        infraction_id: "infraction-Y",
        case_id: None,
        ..LINK
    };
    const EMPTY: CaseSnapshot<'static> = CaseSnapshot {
        guild_id: "guild-A",
        target_user_id: "target-A",
        current_and_complete: true,
        cases: &[],
        infractions: &[],
    };

    fn review(
        cases: &[CaseIdentity<'_>],
        infractions: &[InfractionIdentity<'_>],
    ) -> Option<CaseLinkSummary> {
        let snapshot = CaseSnapshot {
            guild_id: "guild-A",
            target_user_id: "target-A",
            current_and_complete: true,
            cases,
            infractions,
        };
        review_case_links("guild-A", "target-A", Some(snapshot))
    }

    #[test]
    fn a_confirmed_empty_read_is_distinct_from_missing_or_misbound_evidence() {
        assert_eq!(
            review(&[], &[]),
            Some(CaseLinkSummary {
                cases: 0,
                cases_with_infractions: 0,
                linked_infractions: 0,
                unlinked_infractions: 0,
            })
        );
        for read in [
            None,
            Some(CaseSnapshot {
                current_and_complete: false,
                cases: &[FIRST],
                infractions: &[LINK],
                ..EMPTY
            }),
            Some(CaseSnapshot {
                guild_id: "guild-a",
                ..EMPTY
            }),
            Some(CaseSnapshot {
                target_user_id: "target-a",
                ..EMPTY
            }),
        ] {
            assert!(review_case_links("guild-A", "target-A", read).is_none());
        }
    }

    #[test]
    fn repeated_rows_collapse_but_distinct_infractions_on_one_case_count_separately() {
        let other = InfractionIdentity {
            infraction_id: "infraction-x",
            ..LINK
        };
        let summary = review(
            &[FIRST, SECOND, FIRST],
            &[LINK, UNLINKED, other, LINK, UNLINKED],
        )
        .unwrap();
        assert_eq!(
            summary,
            CaseLinkSummary {
                cases: 2,
                cases_with_infractions: 1,
                linked_infractions: 2,
                unlinked_infractions: 1,
            }
        );
        assert_eq!(format!("{summary:#?}"), "CaseLinkSummary([redacted])");
    }

    #[test]
    fn null_is_unlinked_but_an_unresolved_id_never_falls_back_to_a_case_number() {
        assert_eq!(review(&[], &[UNLINKED]).unwrap().unlinked_infractions, 1);
        assert!(review(&[], &[LINK]).is_none());
        for id in ["17", "case-x", "case-Y", ""] {
            let unresolved = InfractionIdentity {
                case_id: Some(id),
                ..LINK
            };
            assert!(review(&[FIRST], &[unresolved]).is_none());
        }
    }

    #[test]
    fn case_ids_and_numbers_must_correspond_in_both_directions() {
        for conflict in [
            CaseIdentity {
                case_id: FIRST.case_id,
                ..SECOND
            },
            CaseIdentity {
                case_number: FIRST.case_number,
                ..SECOND
            },
        ] {
            assert!(review(&[FIRST, conflict], &[]).is_none());
            assert!(review(&[conflict, FIRST], &[]).is_none());
        }
    }

    #[test]
    fn a_repeated_infraction_cannot_change_or_lose_its_case_in_one_snapshot() {
        for case_id in [Some(SECOND.case_id), None] {
            let changed = InfractionIdentity { case_id, ..LINK };
            for rows in [[LINK, changed], [changed, LINK]] {
                assert!(review(&[FIRST, SECOND], &rows).is_none());
            }
        }
    }

    #[test]
    fn foreign_rows_invalidate_even_a_duplicate_or_unlinked_identity() {
        for (guild_id, user_id) in [("guild-B", "target-A"), ("guild-A", "target-B")] {
            let foreign = CaseIdentity {
                guild_id,
                target_user_id: user_id,
                ..FIRST
            };
            assert!(review(&[FIRST, foreign], &[LINK]).is_none());
            for row in [LINK, UNLINKED] {
                let other = InfractionIdentity {
                    guild_id,
                    user_id,
                    ..row
                };
                assert!(review(&[FIRST], &[row, other]).is_none());
            }
        }
    }

    #[test]
    fn matching_malformed_ids_do_not_make_the_join_safe() {
        for id in ["", "*", "x:y", " x", "x y", "x\u{2003}y", "x\0"] {
            let guild = CaseSnapshot {
                guild_id: id,
                ..EMPTY
            };
            let target = CaseSnapshot {
                target_user_id: id,
                ..EMPTY
            };
            assert!(review_case_links(id, "target-A", Some(guild)).is_none());
            assert!(review_case_links("guild-A", id, Some(target)).is_none());
            let case = CaseIdentity {
                case_id: id,
                ..FIRST
            };
            let link = InfractionIdentity {
                case_id: Some(id),
                ..LINK
            };
            assert!(review(&[case], &[link]).is_none());
            let unlinked = InfractionIdentity {
                infraction_id: id,
                ..UNLINKED
            };
            assert!(review(&[], &[unlinked]).is_none());
        }
    }
}
