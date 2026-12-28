//! Offline, one-way previews for confirmed originals and their recorded copies.
//! No message content, provider, reservation or delivery is involved.

pub mod changes;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::{
    concrete_id, valid_language_label, MappingSnapshot, MeshNode, MeshSkip, MeshTarget,
    MessageCreate, MessageMapping,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode<'a> {
    Embedded,
    WebhookNative { alias_id: &'a str },
}

impl fmt::Debug for DisplayMode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Embedded => "Embedded",
            Self::WebhookNative { .. } => "WebhookNative([redacted])",
        })
    }
}

/// A resolved translation_routes row of mode `single` only. Preserve the
/// selected labels verbatim. Supported languages are verified separately.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SingleRoute<'a> {
    pub guild_id: &'a str,
    pub route_id: &'a str,
    pub source_channel_id: &'a str,
    pub target_channel_id: &'a str,
    pub source_language: Option<&'a str>,
    pub target_language: &'a str,
    pub display: DisplayMode<'a>,
    pub enabled: bool,
}

/// Preserve the route identity that a mesh-only lookup does not require.
#[derive(Clone, Copy)]
pub struct RouteMapping<'a> {
    pub route_id: Option<&'a str>,
    pub mapping: MessageMapping<'a>,
}

pub struct RouteSnapshot<'a> {
    snapshot: MappingSnapshot<'a>,
    // (original message, route) -> (target channel, recorded message)
    copies: BTreeMap<(&'a str, &'a str), (&'a str, &'a str)>,
}

impl fmt::Debug for RouteSnapshot<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteSnapshot([redacted])")
    }
}

impl<'a> RouteSnapshot<'a> {
    /// Build once from the complete, current guild mappings across all meshes
    /// and routes. Only unambiguous mesh or route attribution is supported.
    /// An empty slice explicitly confirms there are no active mappings.
    pub fn new(trusted_guild_id: &'a str, rows: &[RouteMapping<'a>]) -> Result<Self, MeshSkip> {
        let snapshot =
            MappingSnapshot::from_rows(trusted_guild_id, rows.iter().map(|row| row.mapping))?;
        let mut copies = BTreeMap::new();
        for row in rows {
            let m = row.mapping;
            let original = snapshot
                .messages
                .get(m.source_message_id)
                .ok_or(MeshSkip::AmbiguousMapping)?;
            if original.is_copy {
                return Err(MeshSkip::AmbiguousMapping);
            }
            let route = match (row.route_id, m.mesh_id) {
                (None, Some(_)) => continue,
                (Some(id), None) if concrete_id(id) => id,
                (Some(_), None) => return Err(MeshSkip::InvalidIdentifier),
                _ => return Err(MeshSkip::AmbiguousMapping),
            };
            // Uniqueness covers the loop key and its destination together.
            // The completed mesh index makes this independent of row order.
            if m.source_channel_id == m.target_channel_id
                || original
                    .mesh_targets
                    .contains(&(route, m.target_channel_id))
                || copies
                    .insert(
                        (m.source_message_id, route),
                        (m.target_channel_id, m.target_message_id),
                    )
                    .is_some()
            {
                return Err(MeshSkip::AmbiguousMapping);
            }
        }
        Ok(Self { snapshot, copies })
    }

    /// Use the complete, current route-aware index for a mixed guild. The
    /// schema uses the mesh or route ID in the same loop key. If a recorded
    /// route already occupies an eligible mesh destination under that ID,
    /// withhold the entire preview. This does not reserve pending copies.
    pub fn plan_mesh_create<'m>(
        &self,
        trusted_guild_id: &str,
        mesh_id: &'m str,
        message_content_confirmed: bool,
        source: MessageCreate<'m>,
        nodes: &[MeshNode<'m>],
    ) -> Result<Vec<MeshTarget<'m>>, MeshSkip> {
        let targets = super::plan_mesh_create(
            trusted_guild_id,
            mesh_id,
            message_content_confirmed,
            source,
            nodes,
            Some(&self.snapshot),
        )?;
        if self
            .copies
            .get(&(source.message_id, mesh_id))
            .is_some_and(|&(channel, _)| {
                targets
                    .iter()
                    .any(|target| target.target_channel_id == channel)
            })
        {
            return Err(MeshSkip::AmbiguousMapping);
        }
        Ok(targets)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteSkip {
    InvalidIdentifier,
    InvalidLanguage,
    ScopeMismatch,
    MessageContentRequired,
    MappingsUnavailable,
    AmbiguousMapping,
    MappedEcho,
    DuplicateRoute,
    SelfMirror,
    NoTargets,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RoutePreview<'a> {
    route: SingleRoute<'a>,
    source_message_id: &'a str,
}

impl fmt::Debug for RoutePreview<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePreview([redacted])")
    }
}

impl<'a> RoutePreview<'a> {
    /// Keep the selection immutable so its retry key always refers to the
    /// validated source, destination and route.
    pub fn route(&self) -> &SingleRoute<'a> {
        &self.route
    }

    pub fn source_message_id(&self) -> &'a str {
        self.source_message_id
    }

    /// Contract 04 preview only. Keep this identifier out of logs.
    pub fn delivery_key(&self) -> String {
        format!(
            "translation:deliver:{}:{}:{}",
            self.source_message_id, self.route.target_channel_id, self.route.route_id
        )
    }
}

impl SingleRoute<'_> {
    fn validate(&self, guild_id: &str) -> Result<(), RouteSkip> {
        if self.guild_id != guild_id {
            return Err(RouteSkip::ScopeMismatch);
        }
        let ids = [
            self.route_id,
            self.source_channel_id,
            self.target_channel_id,
        ];
        let alias = match self.display {
            DisplayMode::Embedded => None,
            DisplayMode::WebhookNative { alias_id } => Some(alias_id),
        };
        if !ids.into_iter().chain(alias).all(concrete_id) {
            return Err(RouteSkip::InvalidIdentifier);
        }
        if self.source_channel_id == self.target_channel_id {
            return Err(RouteSkip::SelfMirror);
        }
        for language in self
            .source_language
            .into_iter()
            .chain([self.target_language])
        {
            if !valid_language_label(language) {
                return Err(RouteSkip::InvalidLanguage);
            }
        }
        Ok(())
    }
}

/// Preview the supplied guild's single routes in exact route ID order.
/// The caller confirms origin, current access, channel ownership, capability
/// and route mode. Supply `None` for stale, partial or missing mappings.
/// The predicate checks the manager's exact delivery scope for a native alias.
/// A match grants no permission, claims no retry key and reserves no quota.
pub fn preview_single_routes<'a>(
    trusted_guild_id: &str,
    message_content_confirmed: bool,
    source: MessageCreate<'a>,
    routes: &[SingleRoute<'a>],
    current: Option<&RouteSnapshot<'_>>,
    mut matches_delivery_scope: impl FnMut(&str, &str, &str, &str) -> bool,
) -> Result<Vec<RoutePreview<'a>>, RouteSkip> {
    if ![
        trusted_guild_id,
        source.guild_id,
        source.channel_id,
        source.message_id,
    ]
    .into_iter()
    .all(concrete_id)
    {
        return Err(RouteSkip::InvalidIdentifier);
    }
    if source.guild_id != trusted_guild_id {
        return Err(RouteSkip::ScopeMismatch);
    }
    if !message_content_confirmed {
        return Err(RouteSkip::MessageContentRequired);
    }
    let current = current.ok_or(RouteSkip::MappingsUnavailable)?;
    if current.snapshot.guild_id != trusted_guild_id {
        return Err(RouteSkip::ScopeMismatch);
    }
    let original = current.snapshot.messages.get(source.message_id);
    if let Some(binding) = original {
        if binding.channel_id != source.channel_id {
            return Err(RouteSkip::AmbiguousMapping);
        }
        if binding.is_copy {
            return Err(RouteSkip::MappedEcho);
        }
    }

    // Validate all rows, including disabled ones, before consulting any alias.
    let mut by_id = BTreeMap::new();
    let mut selectors = BTreeSet::new();
    for route in routes {
        route.validate(trusted_guild_id)?;
        let previous = current.copies.get(&(source.message_id, route.route_id));
        let from_source = route.source_channel_id == source.channel_id;
        if previous.is_some_and(|&(channel, _)| !from_source || route.target_channel_id != channel)
        {
            return Err(RouteSkip::AmbiguousMapping);
        }
        let pending = route.enabled && from_source && previous.is_none();
        let target = (route.route_id, route.target_channel_id);
        if pending && original.is_some_and(|binding| binding.mesh_targets.contains(&target)) {
            return Err(RouteSkip::AmbiguousMapping);
        }
        let selector = (
            route.source_channel_id,
            route.target_channel_id,
            route.target_language,
        );
        if by_id
            .insert(route.route_id, pending.then_some(route))
            .is_some()
            || !selectors.insert(selector)
        {
            return Err(RouteSkip::DuplicateRoute);
        }
    }
    let mut previews = Vec::new();
    for route in by_id.into_values().flatten() {
        if let DisplayMode::WebhookNative { alias_id } = route.display {
            if !matches_delivery_scope(
                trusted_guild_id,
                alias_id,
                "translations-and-language-mesh",
                route.target_channel_id,
            ) {
                continue;
            }
        }
        previews.push(RoutePreview {
            route: *route,
            source_message_id: source.message_id,
        });
    }
    if previews.is_empty() {
        return Err(RouteSkip::NoTargets);
    }
    Ok(previews)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: MessageCreate<'static> = MessageCreate {
        guild_id: "guild",
        channel_id: "from",
        message_id: "original",
    };
    const EMBED: SingleRoute<'static> = SingleRoute {
        guild_id: SOURCE.guild_id,
        route_id: "de",
        source_channel_id: SOURCE.channel_id,
        target_channel_id: "to",
        source_language: None,
        target_language: "de-DE",
        display: DisplayMode::Embedded,
        enabled: true,
    };
    const NATIVE: SingleRoute<'static> = SingleRoute {
        route_id: "es",
        source_language: Some("en"),
        target_language: "es",
        display: DisplayMode::WebhookNative { alias_id: "native" },
        ..EMBED
    };
    const COPY: RouteMapping<'static> = RouteMapping {
        route_id: Some(NATIVE.route_id),
        mapping: MessageMapping {
            guild_id: SOURCE.guild_id,
            mesh_id: None,
            source_channel_id: SOURCE.channel_id,
            source_message_id: SOURCE.message_id,
            target_channel_id: NATIVE.target_channel_id,
            target_message_id: "copy",
        },
    };

    fn no_lookup(_: &str, _: &str, _: &str, _: &str) -> bool {
        panic!("unexpected webhook scope lookup")
    }

    #[test]
    fn same_channel_pair_preserves_both_languages_and_only_replays_the_missing_route() {
        let routes = [NATIVE, EMBED];
        let empty = RouteSnapshot::new("guild", &[]).unwrap();
        let mut calls = 0;
        let previews = preview_single_routes(
            "guild",
            true,
            SOURCE,
            &routes,
            Some(&empty),
            |g, a, m, t| {
                calls += 1;
                (g, a, m, t) == ("guild", "native", "translations-and-language-mesh", "to")
            },
        )
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(previews.len(), 2);
        assert_eq!(previews[0].route().source_language, None);
        assert_eq!(previews[0].route().target_language, "de-DE");
        assert_eq!(previews[1].route().source_language, Some("en"));
        assert_eq!(previews[1].route().display, NATIVE.display);
        assert_eq!(
            previews[0].delivery_key(),
            "translation:deliver:original:to:de"
        );
        assert_eq!(
            previews[1].delivery_key(),
            "translation:deliver:original:to:es"
        );
        assert_eq!(format!("{:?}", previews[1]), "RoutePreview([redacted])");

        let current = RouteSnapshot::new("guild", &[COPY]).unwrap();
        let pending =
            preview_single_routes("guild", true, SOURCE, &routes, Some(&current), no_lookup)
                .unwrap();
        assert_eq!(pending, [previews[0]]);
        let denied = preview_single_routes(
            "guild",
            true,
            SOURCE,
            &routes,
            Some(&empty),
            |_, _, _, _| false,
        )
        .unwrap();
        assert_eq!(denied, pending);
    }

    #[test]
    fn no_reverse_disabled_foreign_or_unconfirmed_preview() {
        let empty = RouteSnapshot::new("guild", &[]).unwrap();
        let foreign = RouteSnapshot::new("elsewhere", &[]).unwrap();
        let check = |intent, source, routes: &[SingleRoute<'_>], snapshot| {
            preview_single_routes("guild", intent, source, routes, snapshot, no_lookup).unwrap_err()
        };
        let reverse = MessageCreate {
            channel_id: "to",
            ..SOURCE
        };
        let disabled = SingleRoute {
            enabled: false,
            ..NATIVE
        };
        assert_eq!(
            check(true, reverse, &[NATIVE], Some(&empty)),
            RouteSkip::NoTargets
        );
        assert_eq!(
            check(true, SOURCE, &[disabled], Some(&empty)),
            RouteSkip::NoTargets
        );
        assert_eq!(
            check(false, SOURCE, &[NATIVE], Some(&empty)),
            RouteSkip::MessageContentRequired
        );
        assert_eq!(
            check(true, SOURCE, &[NATIVE], None),
            RouteSkip::MappingsUnavailable
        );
        assert_eq!(
            check(true, SOURCE, &[NATIVE], Some(&foreign)),
            RouteSkip::ScopeMismatch
        );
    }

    #[test]
    fn validate_the_whole_selection_before_any_native_lookup() {
        let empty = RouteSnapshot::new("guild", &[]).unwrap();
        let check = |change: fn(&mut SingleRoute<'static>)| {
            let mut other = EMBED;
            change(&mut other);
            let routes = [NATIVE, other];
            preview_single_routes("guild", true, SOURCE, &routes, Some(&empty), no_lookup)
                .unwrap_err()
        };
        use RouteSkip::*;
        assert_eq!(check(|r| r.guild_id = "foreign"), ScopeMismatch);
        assert_eq!(check(|r| r.target_channel_id = "from"), SelfMirror);
        assert_eq!(check(|r| r.route_id = "x:y"), InvalidIdentifier);
        assert_eq!(check(|r| r.route_id = "es"), DuplicateRoute);
        assert_eq!(check(|r| r.source_language = Some(" ")), InvalidLanguage);
        assert_eq!(check(|r| r.target_language = " de"), InvalidLanguage);
        assert_eq!(
            check(|r| r.display = DisplayMode::WebhookNative { alias_id: "*" }),
            InvalidIdentifier
        );
        // Changing the source language or disabling a row cannot bypass uniqueness.
        assert_eq!(
            check(|r| {
                r.target_language = NATIVE.target_language;
                r.enabled = false;
            }),
            DuplicateRoute
        );
    }

    #[test]
    fn conflicting_deliveries_and_chained_copies_are_rejected_in_either_order() {
        let second_copy = RouteMapping {
            mapping: MessageMapping {
                target_message_id: "other-copy",
                ..COPY.mapping
            },
            ..COPY
        };
        let chain = RouteMapping {
            route_id: None,
            mapping: MessageMapping {
                mesh_id: Some("mesh"),
                source_channel_id: COPY.mapping.target_channel_id,
                source_message_id: COPY.mapping.target_message_id,
                target_channel_id: "third",
                target_message_id: "downstream",
                ..COPY.mapping
            },
        };
        for other in [second_copy, chain] {
            for order in [[COPY, other], [other, COPY]] {
                assert_eq!(
                    RouteSnapshot::new("guild", &order).unwrap_err(),
                    MeshSkip::AmbiguousMapping
                );
            }
        }
        // Two independently identified routes can share the channel pair.
        let distinct = RouteMapping {
            route_id: Some("de"),
            ..second_copy
        };
        let current = RouteSnapshot::new("guild", &[distinct, COPY]).unwrap();
        assert_eq!(
            preview_single_routes(
                "guild",
                true,
                SOURCE,
                &[NATIVE, EMBED],
                Some(&current),
                no_lookup,
            ),
            Err(RouteSkip::NoTargets)
        );
    }

    const OVERLAP: RouteMapping<'static> = RouteMapping {
        route_id: None,
        mapping: MessageMapping {
            mesh_id: Some(NATIVE.route_id),
            target_message_id: "mesh-copy",
            ..COPY.mapping
        },
    };

    #[test]
    fn mesh_overlap_rejects_both_recording_orders() {
        for rows in [[COPY, OVERLAP], [OVERLAP, COPY]] {
            assert_eq!(
                RouteSnapshot::new("guild", &rows).unwrap_err(),
                MeshSkip::AmbiguousMapping
            );
        }
    }

    #[test]
    fn mesh_overlap_requires_an_exact_pending_route_before_alias_lookup() {
        let snapshot = RouteSnapshot::new("guild", &[OVERLAP]).unwrap();
        let check = |routes: &[SingleRoute<'static>]| {
            preview_single_routes("guild", true, SOURCE, routes, Some(&snapshot), no_lookup)
        };
        let earlier = SingleRoute {
            route_id: "aa",
            target_language: "fr",
            ..NATIVE
        };
        for routes in [[earlier, NATIVE], [NATIVE, earlier]] {
            assert_eq!(check(&routes), Err(RouteSkip::AmbiguousMapping));
        }

        // A different ID or destination remains independent.
        let other = SingleRoute {
            route_id: NATIVE.route_id,
            target_channel_id: "elsewhere",
            ..EMBED
        };
        assert_eq!(check(&[EMBED, other]).unwrap().len(), 2);
        for inactive in [
            SingleRoute {
                enabled: false,
                ..NATIVE
            },
            SingleRoute {
                source_channel_id: "another",
                ..NATIVE
            },
        ] {
            let selected = check(&[inactive, EMBED]).unwrap();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].route().route_id, EMBED.route_id);
        }
    }

    #[test]
    fn mesh_overlap_blocks_the_entire_reverse_preview_only_for_an_eligible_target() {
        let snapshot = RouteSnapshot::new("guild", &[COPY]).unwrap();
        let [home, copied, other] =
            [("from", "en"), ("to", "es"), ("other", "fr")].map(|(channel_id, language)| {
                MeshNode {
                    guild_id: SOURCE.guild_id,
                    mesh_id: NATIVE.route_id,
                    channel_id,
                    language,
                    enabled: true,
                }
            });
        let plan = |nodes: &[MeshNode<'static>]| {
            snapshot.plan_mesh_create("guild", NATIVE.route_id, true, SOURCE, nodes)
        };
        for nodes in [[home, copied, other], [other, copied, home]] {
            assert_eq!(plan(&nodes), Err(MeshSkip::AmbiguousMapping));
        }
        let inactive = MeshNode {
            enabled: false,
            ..copied
        };
        for targets in [plan(&[home, inactive, other]), plan(&[home, other])] {
            let selected = targets.unwrap();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].target_channel_id, "other");
        }
        let distinct = [home, copied].map(|node| MeshNode {
            mesh_id: "independent",
            ..node
        });
        let separate = snapshot
            .plan_mesh_create("guild", "independent", true, SOURCE, &distinct)
            .unwrap();
        assert_eq!(separate.len(), 1);
        assert_eq!(separate[0].target_channel_id, "to");
    }

    #[test]
    fn mesh_overlap_preserves_identity_intent_and_echo_checks() {
        let snapshot = RouteSnapshot::new("guild", &[COPY]).unwrap();
        let nodes = [("from", "en"), ("to", "es")].map(|(channel_id, language)| MeshNode {
            guild_id: SOURCE.guild_id,
            mesh_id: NATIVE.route_id,
            channel_id,
            language,
            enabled: true,
        });
        let plan = |guild, intent, source| {
            snapshot.plan_mesh_create(guild, NATIVE.route_id, intent, source, &nodes)
        };
        let echo = MessageCreate {
            channel_id: "to",
            message_id: "copy",
            ..SOURCE
        };
        assert_eq!(
            plan("guild", false, SOURCE),
            Err(MeshSkip::MessageContentRequired)
        );
        assert_eq!(plan("guild", true, echo), Err(MeshSkip::MappedEcho));
        let foreign = MessageCreate {
            guild_id: "other",
            ..SOURCE
        };
        assert_eq!(plan("other", true, foreign), Err(MeshSkip::ScopeMismatch));
        let unrelated = MessageCreate {
            message_id: "other",
            ..SOURCE
        };
        assert_eq!(plan("guild", true, unrelated).unwrap().len(), 1);
    }

    #[test]
    fn route_and_mesh_copies_cannot_start_another_route() {
        let mesh = RouteMapping {
            route_id: None,
            mapping: MessageMapping {
                mesh_id: Some("mesh"),
                ..COPY.mapping
            },
        };
        let echo = MessageCreate {
            channel_id: "to",
            message_id: "copy",
            ..SOURCE
        };
        let onward = SingleRoute {
            source_channel_id: "to",
            target_channel_id: "next",
            route_id: "next",
            ..NATIVE
        };
        for mapped in [COPY, mesh] {
            let snapshot = RouteSnapshot::new("guild", &[mapped]).unwrap();
            assert_eq!(
                preview_single_routes("guild", true, echo, &[onward], Some(&snapshot), no_lookup),
                Err(RouteSkip::MappedEcho)
            );
        }
        let changed = SingleRoute {
            target_channel_id: "changed",
            ..NATIVE
        };
        let snapshot = RouteSnapshot::new("guild", &[COPY]).unwrap();
        assert_eq!(
            preview_single_routes(
                "guild",
                true,
                SOURCE,
                &[changed],
                Some(&snapshot),
                no_lookup
            ),
            Err(RouteSkip::AmbiguousMapping)
        );
        for row in [
            RouteMapping {
                route_id: None,
                ..COPY
            },
            RouteMapping {
                mapping: mesh.mapping,
                ..COPY
            },
        ] {
            assert_eq!(
                RouteSnapshot::new("guild", &[row]).unwrap_err(),
                MeshSkip::AmbiguousMapping
            );
        }
    }
}
