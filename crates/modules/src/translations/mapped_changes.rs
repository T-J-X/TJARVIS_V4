//! Locate existing mesh copies for an automatic edit or deletion.
//! No creation, translation, permission grant or delivery occurs here.

use std::collections::BTreeMap;
use std::fmt;

use super::{concrete_id, MappingSnapshot, MeshSkip, MessageMapping};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Update,
    Delete,
}

/// The caller identifies a single original message from the supported event.
#[derive(Clone, Copy)]
pub struct MessageChange<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub kind: ChangeKind,
}

/// An exact recorded copy. This metadata conveys no authority to modify it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CopyTarget<'a> {
    pub guild_id: &'a str,
    pub mesh_id: &'a str,
    pub source_channel_id: &'a str,
    pub source_message_id: &'a str,
    pub target_channel_id: &'a str,
    pub target_message_id: &'a str,
    pub kind: ChangeKind,
}

impl fmt::Debug for CopyTarget<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CopyTarget([redacted])")
    }
}

struct Destination<'a> {
    mesh_id: &'a str,
    channel_id: &'a str,
    message_id: &'a str,
}

/// Exact copy addresses derived from the same rows as the guild's loop checks.
pub struct MappedCopies<'a> {
    snapshot: MappingSnapshot<'a>,
    by_source: BTreeMap<&'a str, Vec<Destination<'a>>>,
}

impl fmt::Debug for MappedCopies<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MappedCopies([redacted])")
    }
}

impl<'a> MappedCopies<'a> {
    /// Build once from independently verified, complete and current mappings
    /// for this guild across all routes and meshes. The caller checks retention
    /// and replaces the index after changes. An empty slice asserts no mappings.
    pub fn new(trusted_guild_id: &'a str, rows: &[MessageMapping<'a>]) -> Result<Self, MeshSkip> {
        let snapshot = MappingSnapshot::new(trusted_guild_id, rows)?;
        let mut by_source: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for row in rows {
            // Even a route-only source matters when detecting a chain of copies.
            let copies = by_source.entry(row.source_message_id).or_default();
            if let Some(mesh_id) = row.mesh_id {
                copies.push(Destination {
                    mesh_id,
                    channel_id: row.target_channel_id,
                    message_id: row.target_message_id,
                });
            }
        }
        for copies in by_source.values_mut() {
            copies.sort_unstable_by_key(|copy| copy.channel_id);
        }
        Ok(Self {
            snapshot,
            by_source,
        })
    }
}

/// Select recorded addresses only, ordered by channel ID. Both automatic
/// changes require confirmed message content intent, but neither takes text.
/// Pass `None` for stale, partial or unavailable mapping data. The caller
/// verifies event origin, live mesh and node eligibility, access and current
/// webhook scope separately. This lookup reserves no operation or retry key.
pub fn plan_mesh_change<'a>(
    trusted_guild_id: &str,
    mesh_id: &str,
    message_content_confirmed: bool,
    change: MessageChange<'_>,
    current: Option<&MappedCopies<'a>>,
) -> Result<Vec<CopyTarget<'a>>, MeshSkip> {
    if ![
        trusted_guild_id,
        mesh_id,
        change.guild_id,
        change.channel_id,
        change.message_id,
    ]
    .into_iter()
    .all(concrete_id)
    {
        return Err(MeshSkip::InvalidIdentifier);
    }
    if change.guild_id != trusted_guild_id {
        return Err(MeshSkip::ScopeMismatch);
    }
    if !message_content_confirmed {
        return Err(MeshSkip::MessageContentRequired);
    }
    let current = current.ok_or(MeshSkip::MappingsUnavailable)?;
    if current.snapshot.guild_id != trusted_guild_id {
        return Err(MeshSkip::ScopeMismatch);
    }
    let binding = current
        .snapshot
        .messages
        .get(change.message_id)
        .ok_or(MeshSkip::NoTargets)?;
    if binding.channel_id != change.channel_id {
        return Err(MeshSkip::AmbiguousMapping);
    }
    if binding.is_copy {
        return Err(MeshSkip::MappedEcho);
    }
    let (&source_message_id, copies) = current
        .by_source
        .get_key_value(change.message_id)
        .ok_or(MeshSkip::NoTargets)?;
    let mut targets = Vec::new();
    for copy in copies.iter().filter(|copy| copy.mesh_id == mesh_id) {
        // A target also recorded as an original would propagate an echo.
        // Discard the entire selection even if earlier addresses were valid.
        if current.by_source.contains_key(copy.message_id) {
            return Err(MeshSkip::AmbiguousMapping);
        }
        targets.push(CopyTarget {
            guild_id: current.snapshot.guild_id,
            mesh_id: copy.mesh_id,
            source_channel_id: binding.channel_id,
            source_message_id,
            target_channel_id: copy.channel_id,
            target_message_id: copy.message_id,
            kind: change.kind,
        });
    }
    if targets.is_empty() {
        return Err(MeshSkip::NoTargets);
    }
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUILD: &str = "guild-A";
    const MESH: &str = "mesh-A";
    const ORIGINAL: MessageChange<'static> = MessageChange {
        guild_id: GUILD,
        channel_id: "home",
        message_id: "00042",
        kind: ChangeKind::Update,
    };
    const FIRST: MessageMapping<'static> = MessageMapping {
        guild_id: GUILD,
        mesh_id: Some(MESH),
        source_channel_id: ORIGINAL.channel_id,
        source_message_id: ORIGINAL.message_id,
        target_channel_id: "channel-A",
        target_message_id: "copy-A",
    };
    const LAST: MessageMapping<'static> = MessageMapping {
        target_channel_id: "channel-B",
        target_message_id: "copy-B",
        ..FIRST
    };

    fn select<'a>(
        index: &MappedCopies<'a>,
        change: MessageChange<'_>,
    ) -> Result<Vec<CopyTarget<'a>>, MeshSkip> {
        plan_mesh_change(GUILD, MESH, true, change, Some(index))
    }

    #[test]
    fn changes_keep_only_exact_copies_of_one_original_in_one_mesh() {
        let mut rows = [
            LAST,
            MessageMapping {
                mesh_id: Some("mesh-a"),
                target_message_id: "different-mesh",
                ..FIRST
            },
            MessageMapping {
                mesh_id: None,
                target_message_id: "route-copy",
                ..FIRST
            },
            MessageMapping {
                source_message_id: "42",
                target_message_id: "different-original",
                ..FIRST
            },
            FIRST,
        ];
        for _ in 0..2 {
            let index = MappedCopies::new(GUILD, &rows).unwrap();
            assert_eq!(format!("{index:#?}"), "MappedCopies([redacted])");
            for kind in [ChangeKind::Update, ChangeKind::Delete] {
                let change = MessageChange { kind, ..ORIGINAL };
                let first = CopyTarget {
                    guild_id: GUILD,
                    mesh_id: MESH,
                    source_channel_id: "home",
                    source_message_id: "00042",
                    target_channel_id: "channel-A",
                    target_message_id: "copy-A",
                    kind,
                };
                let last = CopyTarget {
                    target_channel_id: "channel-B",
                    target_message_id: "copy-B",
                    ..first
                };
                let targets = select(&index, change).unwrap();
                assert_eq!(targets, [first, last]);
                assert_eq!(format!("{:?}", targets[0]), "CopyTarget([redacted])");
            }
            let other = MessageChange {
                message_id: "42",
                ..ORIGINAL
            };
            let targets = select(&index, other).unwrap();
            assert_eq!(targets.len(), 1);
            assert_eq!(targets[0].target_message_id, "different-original");
            rows.reverse();
        }
    }

    #[test]
    fn both_kinds_require_intent_and_current_evidence_without_a_create_fallback() {
        let current = MappedCopies::new(GUILD, &[FIRST]).unwrap();
        let empty = MappedCopies::new(GUILD, &[]).unwrap();
        for kind in [ChangeKind::Update, ChangeKind::Delete] {
            let event = MessageChange { kind, ..ORIGINAL };
            assert_eq!(
                plan_mesh_change(GUILD, MESH, false, event, Some(&current)),
                Err(MeshSkip::MessageContentRequired)
            );
            assert_eq!(
                plan_mesh_change(GUILD, MESH, true, event, None),
                Err(MeshSkip::MappingsUnavailable)
            );
            assert_eq!(select(&empty, event), Err(MeshSkip::NoTargets));
            assert_eq!(select(&current, event).unwrap().len(), 1);
        }
    }

    #[test]
    fn guild_channel_and_mesh_bindings_are_exact() {
        let index = MappedCopies::new(GUILD, &[FIRST]).unwrap();
        let other = "guild-a";
        let foreign = MappedCopies::new(other, &[]).unwrap();
        let wrong = MessageChange {
            guild_id: other,
            ..ORIGINAL
        };
        assert_eq!(select(&index, wrong), Err(MeshSkip::ScopeMismatch));
        assert_eq!(select(&foreign, ORIGINAL), Err(MeshSkip::ScopeMismatch));
        let moved = MessageChange {
            channel_id: "Home",
            ..ORIGINAL
        };
        assert_eq!(select(&index, moved), Err(MeshSkip::AmbiguousMapping));
        let missing = MessageChange {
            message_id: "42",
            ..ORIGINAL
        };
        assert_eq!(select(&index, missing), Err(MeshSkip::NoTargets));
        assert_eq!(
            plan_mesh_change(GUILD, "mesh-a", true, ORIGINAL, Some(&index)),
            Err(MeshSkip::NoTargets)
        );
        for invalid in ["", "*", " home", "mesh:1", "x\0"] {
            let change = MessageChange {
                message_id: invalid,
                ..ORIGINAL
            };
            assert_eq!(select(&index, change), Err(MeshSkip::InvalidIdentifier));
            assert_eq!(
                plan_mesh_change(GUILD, invalid, true, ORIGINAL, Some(&index)),
                Err(MeshSkip::InvalidIdentifier)
            );
        }
    }

    #[test]
    fn chains_and_echoes_across_meshes_and_routes_discard_the_entire_change() {
        for mesh_id in [Some(MESH), Some("other-mesh"), None] {
            let downstream = MessageMapping {
                guild_id: GUILD,
                mesh_id,
                source_channel_id: LAST.target_channel_id,
                source_message_id: LAST.target_message_id,
                target_channel_id: "channel-C",
                target_message_id: "copy-C",
            };
            for rows in [[FIRST, LAST, downstream], [downstream, LAST, FIRST]] {
                let index = MappedCopies::new(GUILD, &rows).unwrap();
                for kind in [ChangeKind::Update, ChangeKind::Delete] {
                    let event = MessageChange { kind, ..ORIGINAL };
                    assert_eq!(select(&index, event), Err(MeshSkip::AmbiguousMapping));
                    for copy in [LAST, downstream] {
                        let echo = MessageChange {
                            channel_id: copy.target_channel_id,
                            message_id: copy.target_message_id,
                            ..event
                        };
                        assert_eq!(select(&index, echo), Err(MeshSkip::MappedEcho));
                    }
                }
            }
        }
    }

    #[test]
    fn foreign_same_channel_and_conflicting_rows_cannot_form_a_partial_index() {
        let foreign = MessageMapping {
            guild_id: "guild-B",
            ..LAST
        };
        assert_eq!(
            MappedCopies::new(GUILD, &[FIRST, foreign]).unwrap_err(),
            MeshSkip::ScopeMismatch
        );
        for invalid in [
            MessageMapping {
                target_channel_id: ORIGINAL.channel_id,
                ..LAST
            },
            MessageMapping {
                target_message_id: ORIGINAL.message_id,
                ..LAST
            },
            MessageMapping {
                target_channel_id: FIRST.target_channel_id,
                ..LAST
            },
            MessageMapping {
                target_message_id: FIRST.target_message_id,
                ..LAST
            },
        ] {
            assert_eq!(
                MappedCopies::new(GUILD, &[FIRST, invalid]).unwrap_err(),
                MeshSkip::AmbiguousMapping
            );
        }
    }
}
