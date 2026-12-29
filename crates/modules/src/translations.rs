//! Metadata-only planning for one-way routes, mesh messages and recorded copies.

pub mod channel_preview;
pub mod exclusions;
pub mod language_check;
pub mod mapped_changes;
pub mod replies;
pub mod single_route;
pub mod timestamps;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The caller checks the event kind and origin before extracting these IDs.
#[derive(Clone, Copy)]
pub struct MessageCreate<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
}

/// One row from the selected mesh, including disabled nodes.
#[derive(Clone, Copy)]
pub struct MeshNode<'a> {
    pub guild_id: &'a str,
    pub mesh_id: &'a str,
    pub channel_id: &'a str,
    pub language: &'a str,
    pub enabled: bool,
}

/// The part of a current translation mapping needed for loop prevention.
/// Copies without a mesh ID still identify echoes from non-mesh translations.
#[derive(Clone, Copy)]
pub struct MessageMapping<'a> {
    pub guild_id: &'a str,
    pub mesh_id: Option<&'a str>,
    pub source_channel_id: &'a str,
    pub source_message_id: &'a str,
    pub target_channel_id: &'a str,
    pub target_message_id: &'a str,
}

/// A candidate destination. No route, reservation or delivery is implied.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MeshTarget<'a> {
    pub guild_id: &'a str,
    pub mesh_id: &'a str,
    pub source_channel_id: &'a str,
    pub source_message_id: &'a str,
    pub source_language: &'a str,
    pub target_channel_id: &'a str,
    pub target_language: &'a str,
}

impl fmt::Debug for MeshTarget<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MeshTarget([redacted])")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshSkip {
    InvalidIdentifier,
    ScopeMismatch,
    MessageContentRequired,
    InvalidLanguage,
    DuplicateChannel,
    SourceUnavailable,
    MappingsUnavailable,
    AmbiguousMapping,
    MappedEcho,
    NoTargets,
}

fn concrete_id(value: &str) -> bool {
    crate::valid_key_segment(value)
}

fn valid_language_label(language: &str) -> bool {
    language.trim() == language
        && !language.chars().any(char::is_control)
        && language.chars().any(char::is_alphabetic)
}

/// A reusable index of current mappings for one guild. All IDs are borrowed.
pub struct MappingSnapshot<'a> {
    guild_id: &'a str,
    messages: BTreeMap<&'a str, MessageBinding<'a>>,
}

struct MessageBinding<'a> {
    channel_id: &'a str,
    is_copy: bool,
    // A mesh can map an original to each target channel at most once.
    mesh_targets: BTreeSet<(&'a str, &'a str)>,
}

impl fmt::Debug for MappingSnapshot<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MappingSnapshot([redacted])")
    }
}

impl<'a> MappingSnapshot<'a> {
    /// Build once from a complete, current guild snapshot across all meshes
    /// and routes. An empty slice asserts that the guild has no active mappings.
    /// The caller establishes freshness and replaces the index after changes.
    pub fn new(
        trusted_guild_id: &'a str,
        mappings: &[MessageMapping<'a>],
    ) -> Result<Self, MeshSkip> {
        Self::from_rows(trusted_guild_id, mappings.iter().copied())
    }

    // Route-aware snapshots share these exact identity and echo checks
    // without copying the entire guild inventory into a temporary vector.
    fn from_rows(
        trusted_guild_id: &'a str,
        mappings: impl IntoIterator<Item = MessageMapping<'a>>,
    ) -> Result<Self, MeshSkip> {
        if !concrete_id(trusted_guild_id) {
            return Err(MeshSkip::InvalidIdentifier);
        }
        let mut snapshot = Self {
            guild_id: trusted_guild_id,
            messages: BTreeMap::new(),
        };
        for row in mappings {
            if ![
                row.guild_id,
                row.source_channel_id,
                row.source_message_id,
                row.target_channel_id,
                row.target_message_id,
            ]
            .into_iter()
            .chain(row.mesh_id)
            .all(concrete_id)
            {
                return Err(MeshSkip::InvalidIdentifier);
            }
            if row.guild_id != trusted_guild_id {
                return Err(MeshSkip::ScopeMismatch);
            }
            if row.source_message_id == row.target_message_id {
                return Err(MeshSkip::AmbiguousMapping);
            }
            let copy = snapshot.bind(row.target_message_id, row.target_channel_id)?;
            if copy.is_copy {
                return Err(MeshSkip::AmbiguousMapping);
            }
            copy.is_copy = true;

            let original = snapshot.bind(row.source_message_id, row.source_channel_id)?;
            let Some(mesh_id) = row.mesh_id else {
                continue;
            };
            if row.source_channel_id == row.target_channel_id
                || !original
                    .mesh_targets
                    .insert((mesh_id, row.target_channel_id))
            {
                return Err(MeshSkip::AmbiguousMapping);
            }
        }
        Ok(snapshot)
    }

    fn bind(
        &mut self,
        message_id: &'a str,
        channel_id: &'a str,
    ) -> Result<&mut MessageBinding<'a>, MeshSkip> {
        let binding = self.messages.entry(message_id).or_insert(MessageBinding {
            channel_id,
            is_copy: false,
            mesh_targets: BTreeSet::new(),
        });
        if binding.channel_id != channel_id {
            return Err(MeshSkip::AmbiguousMapping);
        }
        Ok(binding)
    }
}

/// Select the enabled, still-unmapped destinations in exact channel ID order.
///
/// Supply a trusted guild, the current selected mesh and its complete node set.
/// The caller checks guild ownership, access, capability and origin independently.
/// Pass `true` only for confirmed `MESSAGE_CONTENT`. Manual translation is separate.
///
/// Use `None` if the snapshot is stale, incomplete or unavailable. After one
/// guild-local lookup only the selected mesh nodes and this message's copies
/// are examined. No external lookup or freshness check occurs here.
/// A snapshot cannot prevent concurrent sends. The caller still needs atomic
/// loop protection, metering, throttling and idempotent delivery before sending.
pub fn plan_mesh_create<'a>(
    trusted_guild_id: &str,
    mesh_id: &'a str,
    message_content_confirmed: bool,
    source: MessageCreate<'a>,
    nodes: &[MeshNode<'a>],
    current_guild_mappings: Option<&MappingSnapshot<'_>>,
) -> Result<Vec<MeshTarget<'a>>, MeshSkip> {
    if ![
        trusted_guild_id,
        mesh_id,
        source.guild_id,
        source.channel_id,
        source.message_id,
    ]
    .into_iter()
    .all(concrete_id)
    {
        return Err(MeshSkip::InvalidIdentifier);
    }
    if source.guild_id != trusted_guild_id {
        return Err(MeshSkip::ScopeMismatch);
    }
    if !message_content_confirmed {
        return Err(MeshSkip::MessageContentRequired);
    }
    let mappings = current_guild_mappings.ok_or(MeshSkip::MappingsUnavailable)?;
    if mappings.guild_id != trusted_guild_id {
        return Err(MeshSkip::ScopeMismatch);
    }

    let mut candidates = BTreeMap::new();
    for node in nodes {
        if ![node.guild_id, node.mesh_id, node.channel_id]
            .into_iter()
            .all(concrete_id)
        {
            return Err(MeshSkip::InvalidIdentifier);
        }
        if node.guild_id != trusted_guild_id || node.mesh_id != mesh_id {
            return Err(MeshSkip::ScopeMismatch);
        }
        // Preserve labels verbatim. Supported languages are checked separately.
        if !valid_language_label(node.language) {
            return Err(MeshSkip::InvalidLanguage);
        }
        // The schema requires a unique (mesh_id, channel_id) even when disabled.
        if candidates.insert(node.channel_id, *node).is_some() {
            return Err(MeshSkip::DuplicateChannel);
        }
    }
    let origin = candidates
        .remove(source.channel_id)
        .filter(|node| node.enabled)
        .ok_or(MeshSkip::SourceUnavailable)?;
    if let Some(binding) = mappings.messages.get(source.message_id) {
        if binding.channel_id != source.channel_id {
            return Err(MeshSkip::AmbiguousMapping);
        }
        if binding.is_copy {
            return Err(MeshSkip::MappedEcho);
        }
        for &(mesh, channel) in &binding.mesh_targets {
            // A missing target indicates a stale or contradictory selection.
            if mesh == mesh_id && candidates.remove(channel).is_none() {
                return Err(MeshSkip::AmbiguousMapping);
            }
        }
    }

    let targets: Vec<_> = candidates
        .into_values()
        .filter(|node| node.enabled)
        .map(|node| MeshTarget {
            guild_id: source.guild_id,
            mesh_id,
            source_channel_id: source.channel_id,
            source_message_id: source.message_id,
            source_language: origin.language,
            target_channel_id: node.channel_id,
            target_language: node.language,
        })
        .collect();
    if targets.is_empty() {
        return Err(MeshSkip::NoTargets);
    }
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: MeshNode<'static> = MeshNode {
        guild_id: "guild-A",
        mesh_id: "mesh-A",
        channel_id: "home",
        language: "en",
        enabled: true,
    };
    const FIRST: MeshNode<'static> = MeshNode {
        channel_id: "channel-10",
        language: "pt-BR",
        ..HOME
    };
    const LAST: MeshNode<'static> = MeshNode {
        channel_id: "channel-2",
        language: "ja",
        ..HOME
    };
    const CREATE: MessageCreate<'static> = MessageCreate {
        guild_id: HOME.guild_id,
        channel_id: HOME.channel_id,
        message_id: "00042",
    };
    const COPY: MessageMapping<'static> = MessageMapping {
        guild_id: HOME.guild_id,
        mesh_id: Some(HOME.mesh_id),
        source_channel_id: HOME.channel_id,
        source_message_id: CREATE.message_id,
        target_channel_id: FIRST.channel_id,
        target_message_id: "copy-A",
    };

    fn plan(
        nodes: &[MeshNode<'static>],
        mappings: &[MessageMapping<'_>],
    ) -> Result<Vec<MeshTarget<'static>>, MeshSkip> {
        let snapshot = MappingSnapshot::new(HOME.guild_id, mappings)?;
        plan_mesh_create(
            HOME.guild_id,
            HOME.mesh_id,
            true,
            CREATE,
            nodes,
            Some(&snapshot),
        )
    }

    #[test]
    fn fanout_is_stable_and_preserves_each_destination_and_language() {
        let disabled = MeshNode {
            enabled: false,
            channel_id: "off",
            ..FIRST
        };
        let first = MeshTarget {
            guild_id: HOME.guild_id,
            mesh_id: HOME.mesh_id,
            source_channel_id: HOME.channel_id,
            source_message_id: "00042",
            source_language: "en",
            target_channel_id: FIRST.channel_id,
            target_language: "pt-BR",
        };
        let last = MeshTarget {
            target_channel_id: LAST.channel_id,
            target_language: "ja",
            ..first
        };
        for nodes in [[LAST, disabled, HOME, FIRST], [FIRST, HOME, LAST, disabled]] {
            let targets = plan(&nodes, &[]).unwrap();
            assert_eq!(targets, [first, last]);
            assert_eq!(format!("{targets:#?}").matches("[redacted]").count(), 2);
            assert_eq!(format!("{:?}", targets[0]), "MeshTarget([redacted])");
        }
    }

    #[test]
    fn only_the_exact_source_and_mesh_lose_already_mapped_destinations() {
        let nodes = [HOME, FIRST, LAST];
        let all = plan(&nodes, &[]).unwrap();
        for other in [
            MessageMapping {
                mesh_id: None,
                ..COPY
            },
            MessageMapping {
                mesh_id: Some("mesh-a"),
                ..COPY
            },
            MessageMapping {
                source_message_id: "42",
                ..COPY
            },
        ] {
            assert_eq!(plan(&nodes, &[other]).unwrap(), all);
        }
        assert_eq!(plan(&nodes, &[COPY]).unwrap(), all[1..]);
        let second = MessageMapping {
            target_channel_id: LAST.channel_id,
            target_message_id: "copy-B",
            ..COPY
        };
        assert_eq!(plan(&nodes, &[second, COPY]), Err(MeshSkip::NoTargets));
    }

    #[test]
    fn reverse_path_blocks_echoes_from_any_mesh_or_route_but_allows_an_original() {
        for mesh_id in [COPY.mesh_id, Some("other-mesh"), None] {
            let row = MessageMapping { mesh_id, ..COPY };
            let snapshot = MappingSnapshot::new(HOME.guild_id, &[row]).unwrap();
            let reverse = |message_id| {
                let source = MessageCreate {
                    channel_id: FIRST.channel_id,
                    message_id,
                    ..CREATE
                };
                plan_mesh_create(
                    HOME.guild_id,
                    HOME.mesh_id,
                    true,
                    source,
                    &[HOME, FIRST],
                    Some(&snapshot),
                )
            };
            assert_eq!(reverse(COPY.target_message_id), Err(MeshSkip::MappedEcho));
            let back = reverse("new-message").unwrap();
            assert_eq!(back.len(), 1);
            assert_eq!(back[0].source_channel_id, FIRST.channel_id);
            assert_eq!(back[0].source_language, FIRST.language);
            assert_eq!(back[0].target_channel_id, HOME.channel_id);
            assert_eq!(back[0].target_language, HOME.language);
        }
    }

    #[test]
    fn intent_and_current_mapping_knowledge_are_independent_requirements() {
        let nodes = &[HOME, FIRST];
        let empty = MappingSnapshot::new(HOME.guild_id, &[]).unwrap();
        let check = |intent, mappings| {
            plan_mesh_create(HOME.guild_id, HOME.mesh_id, intent, CREATE, nodes, mappings)
        };
        assert_eq!(
            check(false, Some(&empty)),
            Err(MeshSkip::MessageContentRequired)
        );
        assert_eq!(check(true, None), Err(MeshSkip::MappingsUnavailable));
        assert_eq!(check(true, Some(&empty)).unwrap().len(), 1);
    }

    #[test]
    fn one_snapshot_serves_unrelated_originals_without_reusing_their_targets() {
        let other = MessageMapping {
            source_channel_id: FIRST.channel_id,
            source_message_id: "second-original",
            target_channel_id: LAST.channel_id,
            target_message_id: "second-copy",
            ..COPY
        };
        let snapshot = MappingSnapshot::new(HOME.guild_id, &[COPY, other]).unwrap();
        assert_eq!(format!("{snapshot:#?}"), "MappingSnapshot([redacted])");
        let nodes = [HOME, FIRST, LAST];
        let select = |event| {
            plan_mesh_create(
                HOME.guild_id,
                HOME.mesh_id,
                true,
                event,
                &nodes,
                Some(&snapshot),
            )
        };
        let second = MessageCreate {
            channel_id: other.source_channel_id,
            message_id: other.source_message_id,
            ..CREATE
        };
        for (event, expected) in [(CREATE, LAST), (second, HOME), (CREATE, LAST)] {
            let targets = select(event).unwrap();
            assert_eq!(targets.len(), 1);
            assert_eq!(targets[0].source_message_id, event.message_id);
            assert_eq!(targets[0].target_channel_id, expected.channel_id);
        }
        let wrong_channel = MessageCreate {
            channel_id: LAST.channel_id,
            ..CREATE
        };
        assert_eq!(select(wrong_channel), Err(MeshSkip::AmbiguousMapping));

        // A formerly mapped destination disappeared from the node selection.
        assert_eq!(
            plan_mesh_create(
                HOME.guild_id,
                HOME.mesh_id,
                true,
                CREATE,
                &[HOME, LAST],
                Some(&snapshot)
            ),
            Err(MeshSkip::AmbiguousMapping)
        );
    }

    #[test]
    fn exact_guild_and_mesh_bindings_apply_to_the_entire_snapshot() {
        let foreign = "guild-a";
        let nodes = [HOME, FIRST, LAST];
        let empty = MappingSnapshot::new(HOME.guild_id, &[]).unwrap();
        let wrong_guild = MessageCreate {
            guild_id: foreign,
            ..CREATE
        };
        for (trusted, event) in [(foreign, CREATE), (HOME.guild_id, wrong_guild)] {
            assert_eq!(
                plan_mesh_create(trusted, HOME.mesh_id, true, event, &nodes, Some(&empty)),
                Err(MeshSkip::ScopeMismatch)
            );
        }
        let foreign_empty = MappingSnapshot::new(foreign, &[]).unwrap();
        assert_eq!(
            plan_mesh_create(
                HOME.guild_id,
                HOME.mesh_id,
                true,
                CREATE,
                &nodes,
                Some(&foreign_empty)
            ),
            Err(MeshSkip::ScopeMismatch)
        );
        for node in [
            MeshNode {
                guild_id: foreign,
                ..LAST
            },
            MeshNode {
                mesh_id: "mesh-a",
                ..LAST
            },
        ] {
            assert_eq!(
                plan(&[HOME, FIRST, node], &[]),
                Err(MeshSkip::ScopeMismatch)
            );
        }
        let row = MessageMapping {
            guild_id: foreign,
            ..COPY
        };
        assert_eq!(plan(&nodes, &[COPY, row]), Err(MeshSkip::ScopeMismatch));
    }

    #[test]
    fn disabled_and_duplicate_nodes_cannot_supply_an_ambiguous_binding() {
        let off = MeshNode {
            enabled: false,
            ..HOME
        };
        for nodes in [&[FIRST][..], &[off, FIRST][..]] {
            assert_eq!(plan(nodes, &[]), Err(MeshSkip::SourceUnavailable));
        }
        assert_eq!(plan(&[HOME], &[]), Err(MeshSkip::NoTargets));
        for repeat in [
            HOME,
            off,
            FIRST,
            MeshNode {
                language: "de",
                ..FIRST
            },
        ] {
            assert_eq!(
                plan(&[HOME, FIRST, repeat], &[]),
                Err(MeshSkip::DuplicateChannel)
            );
        }
    }

    #[test]
    fn malformed_identifiers_and_language_labels_discard_the_whole_plan() {
        let empty = MappingSnapshot::new(HOME.guild_id, &[]).unwrap();
        for bad in ["", "*", "a b", "a:b", "id\u{85}", "id\0", " id"] {
            assert_eq!(
                MappingSnapshot::new(bad, &[]).unwrap_err(),
                MeshSkip::InvalidIdentifier
            );
            let event = MessageCreate {
                message_id: bad,
                ..CREATE
            };
            assert_eq!(
                plan_mesh_create(
                    HOME.guild_id,
                    HOME.mesh_id,
                    true,
                    event,
                    &[HOME, FIRST],
                    Some(&empty)
                ),
                Err(MeshSkip::InvalidIdentifier)
            );
            let node = MeshNode {
                channel_id: bad,
                ..LAST
            };
            assert_eq!(
                plan(&[HOME, FIRST, node], &[]),
                Err(MeshSkip::InvalidIdentifier)
            );
            let row = MessageMapping {
                mesh_id: Some(bad),
                ..COPY
            };
            assert_eq!(
                plan(&[HOME, FIRST], &[row]),
                Err(MeshSkip::InvalidIdentifier)
            );
        }
        for language in ["", " ", "*", " en", "fr\u{a0}", "en\0US", "de\nDE"] {
            for nodes in [
                [MeshNode { language, ..HOME }, FIRST, LAST],
                [HOME, FIRST, MeshNode { language, ..LAST }],
            ] {
                assert_eq!(plan(&nodes, &[]), Err(MeshSkip::InvalidLanguage));
            }
        }
    }

    #[test]
    fn contradictory_or_stale_copies_never_leak_a_partial_plan() {
        for row in [
            COPY,
            MessageMapping {
                target_message_id: "other-copy",
                ..COPY
            },
            MessageMapping {
                target_channel_id: LAST.channel_id,
                ..COPY
            },
            MessageMapping {
                target_channel_id: "removed",
                target_message_id: "copy-B",
                ..COPY
            },
            MessageMapping {
                source_channel_id: "wrong-source",
                target_channel_id: LAST.channel_id,
                target_message_id: "copy-B",
                ..COPY
            },
            MessageMapping {
                target_message_id: CREATE.message_id,
                ..COPY
            },
        ] {
            assert_eq!(
                plan(&[HOME, FIRST, LAST], &[COPY, row]),
                Err(MeshSkip::AmbiguousMapping)
            );
        }
    }

    #[test]
    fn two_originals_cannot_claim_one_copy_even_in_different_meshes() {
        for mesh_id in [COPY.mesh_id, Some("other-mesh"), None] {
            for target_channel_id in [FIRST.channel_id, LAST.channel_id] {
                let conflict = MessageMapping {
                    mesh_id,
                    source_message_id: "other-original",
                    target_channel_id,
                    ..COPY
                };
                for rows in [[COPY, conflict], [conflict, COPY]] {
                    assert_eq!(
                        MappingSnapshot::new(HOME.guild_id, &rows).unwrap_err(),
                        MeshSkip::AmbiguousMapping
                    );
                }
            }
        }
    }
}
