//! Resolve existing one-way copies for an automatic update or deletion.
//! A recorded address does not establish ownership or permission to act.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::{concrete_id, DisplayMode, RouteSkip, RouteSnapshot, SingleRoute};
use crate::translations::mapped_changes::{ChangeKind, MessageChange};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RouteCopyTarget<'a> {
    pub guild_id: &'a str,
    pub route_id: &'a str,
    pub source_channel_id: &'a str,
    pub source_message_id: &'a str,
    pub target_channel_id: &'a str,
    pub target_message_id: &'a str,
    pub kind: ChangeKind,
}

impl fmt::Debug for RouteCopyTarget<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteCopyTarget([redacted])")
    }
}

/// Supply an independently confirmed original, current single routes and the
/// latest complete guild snapshot. Rebuild it after any mapping change.
/// Withhold stale or partial mappings. The caller verifies access, retention,
/// original language and delivery mode, and historical ownership.
/// For native routes, require one current manager match on the exact guild,
/// alias, module and target channel. No creation or delivery key is selected.
pub fn plan_route_change<'a>(
    trusted_guild_id: &str,
    message_content_confirmed: bool,
    change: MessageChange<'_>,
    routes: &[SingleRoute<'_>],
    current: Option<&RouteSnapshot<'a>>,
    mut matches_delivery_scope: impl FnMut(&str, &str, &str, &str) -> bool,
) -> Result<Vec<RouteCopyTarget<'a>>, RouteSkip> {
    if ![
        trusted_guild_id,
        change.guild_id,
        change.channel_id,
        change.message_id,
    ]
    .into_iter()
    .all(concrete_id)
    {
        return Err(RouteSkip::InvalidIdentifier);
    }
    if change.guild_id != trusted_guild_id {
        return Err(RouteSkip::ScopeMismatch);
    }
    if !message_content_confirmed {
        return Err(RouteSkip::MessageContentRequired);
    }
    let current = current.ok_or(RouteSkip::MappingsUnavailable)?;
    if current.snapshot.guild_id != trusted_guild_id {
        return Err(RouteSkip::ScopeMismatch);
    }
    let (&source_message_id, original) = current
        .snapshot
        .messages
        .get_key_value(change.message_id)
        .ok_or(RouteSkip::NoTargets)?;
    if original.channel_id != change.channel_id {
        return Err(RouteSkip::AmbiguousMapping);
    }
    if original.is_copy {
        return Err(RouteSkip::MappedEcho);
    }

    let mut by_id = BTreeMap::new();
    let mut selectors = BTreeSet::new();
    for route in routes {
        route.validate(trusted_guild_id)?;
        let selector = (
            route.source_channel_id,
            route.target_channel_id,
            route.target_language,
        );
        if by_id.insert(route.route_id, route).is_some() || !selectors.insert(selector) {
            return Err(RouteSkip::DuplicateRoute);
        }
    }

    // The primary key is ordered by original then route. Only visit this
    // original's recorded route copies, even when several share a channel.
    let mut candidates = Vec::new();
    for (&(message, route_id), &(target_channel_id, target_message_id)) in
        current.copies.range((source_message_id, "")..)
    {
        if message != source_message_id {
            break;
        }
        let Some(route) = by_id.get(route_id) else {
            continue;
        };
        if route.source_channel_id != original.channel_id
            || route.target_channel_id != target_channel_id
        {
            return Err(RouteSkip::AmbiguousMapping);
        }
        if route.enabled {
            candidates.push((
                route.display,
                RouteCopyTarget {
                    guild_id: current.snapshot.guild_id,
                    route_id,
                    source_channel_id: original.channel_id,
                    source_message_id,
                    target_channel_id,
                    target_message_id,
                    kind: change.kind,
                },
            ));
        }
    }

    // Resolve aliases only after every candidate has an unambiguous binding.
    let targets: Vec<_> = candidates
        .into_iter()
        .filter_map(|(display, target)| match display {
            DisplayMode::Embedded => Some(target),
            DisplayMode::WebhookNative { alias_id } => matches_delivery_scope(
                target.guild_id,
                alias_id,
                "translations-and-language-mesh",
                target.target_channel_id,
            )
            .then_some(target),
        })
        .collect();
    if targets.is_empty() {
        return Err(RouteSkip::NoTargets);
    }
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translations::{single_route::RouteMapping, MessageMapping};

    const ORIGINAL: MessageChange<'static> = MessageChange {
        guild_id: "guild",
        channel_id: "source",
        message_id: "original",
        kind: ChangeKind::Update,
    };
    const DE: SingleRoute<'static> = SingleRoute {
        guild_id: ORIGINAL.guild_id,
        route_id: "de",
        source_channel_id: ORIGINAL.channel_id,
        target_channel_id: "shared",
        source_language: None,
        target_language: "de",
        display: DisplayMode::Embedded,
        enabled: true,
    };
    const ES: SingleRoute<'static> = SingleRoute {
        route_id: "es",
        target_language: "es",
        ..DE
    };
    const NATIVE: SingleRoute<'static> = SingleRoute {
        display: DisplayMode::WebhookNative { alias_id: "relay" },
        ..DE
    };

    fn recorded(route_id: &'static str, copy: &'static str) -> RouteMapping<'static> {
        RouteMapping {
            route_id: Some(route_id),
            mapping: MessageMapping {
                guild_id: ORIGINAL.guild_id,
                mesh_id: None,
                source_channel_id: ORIGINAL.channel_id,
                source_message_id: ORIGINAL.message_id,
                target_channel_id: DE.target_channel_id,
                target_message_id: copy,
            },
        }
    }

    fn no_lookup(_: &str, _: &str, _: &str, _: &str) -> bool {
        panic!("unexpected alias lookup")
    }

    #[test]
    fn changes_follow_recorded_route_and_message_even_when_channels_are_shared() {
        let current = RouteSnapshot::new(
            "guild",
            &[
                recorded("es", "spanish-copy"),
                recorded("de", "german-copy"),
            ],
        )
        .unwrap();
        for kind in [ChangeKind::Update, ChangeKind::Delete] {
            let targets = plan_route_change(
                "guild",
                true,
                MessageChange { kind, ..ORIGINAL },
                &[ES, DE],
                Some(&current),
                no_lookup,
            )
            .unwrap();
            let german = RouteCopyTarget {
                guild_id: "guild",
                route_id: "de",
                source_channel_id: "source",
                source_message_id: "original",
                target_channel_id: "shared",
                target_message_id: "german-copy",
                kind,
            };
            let spanish = RouteCopyTarget {
                route_id: "es",
                target_message_id: "spanish-copy",
                ..german
            };
            assert_eq!(targets, [german, spanish]);
            assert_eq!(format!("{:?}", targets[0]), "RouteCopyTarget([redacted])");
        }
    }

    #[test]
    fn disabling_or_removing_a_native_route_keeps_only_the_other_copy() {
        let current =
            RouteSnapshot::new("guild", &[recorded("de", "old"), recorded("es", "kept")]).unwrap();
        let disabled = SingleRoute {
            enabled: false,
            ..NATIVE
        };
        let routes = [ES, disabled];
        for active in [&routes[..1], &routes[..]] {
            let selected =
                plan_route_change("guild", true, ORIGINAL, active, Some(&current), no_lookup)
                    .unwrap();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].target_message_id, "kept");
        }
    }

    #[test]
    fn ambiguous_routes_block_the_whole_change_before_alias_lookup() {
        let current =
            RouteSnapshot::new("guild", &[recorded("de", "one"), recorded("es", "two")]).unwrap();
        let check = |change: fn(&mut SingleRoute<'static>)| {
            let mut other = ES;
            change(&mut other);
            let routes = [NATIVE, other];
            plan_route_change("guild", true, ORIGINAL, &routes, Some(&current), no_lookup)
                .unwrap_err()
        };
        assert_eq!(
            check(|r| r.target_channel_id = "new"),
            RouteSkip::AmbiguousMapping
        );
        assert_eq!(
            check(|r| r.source_channel_id = "new"),
            RouteSkip::AmbiguousMapping
        );
        assert_eq!(check(|r| r.route_id = "de"), RouteSkip::DuplicateRoute);
        assert_eq!(
            check(|r| r.target_language = "de"),
            RouteSkip::DuplicateRoute
        );
        assert_eq!(check(|r| r.guild_id = "foreign"), RouteSkip::ScopeMismatch);
    }

    #[test]
    fn require_original_scope_intent_and_current_mappings() {
        let index = RouteSnapshot::new("guild", &[recorded("de", "copy")]).unwrap();
        let foreign = RouteSnapshot::new("foreign", &[]).unwrap();
        let check = |intent, change, current| {
            plan_route_change("guild", intent, change, &[NATIVE], current, no_lookup).unwrap_err()
        };
        let echo = MessageChange {
            channel_id: "shared",
            message_id: "copy",
            ..ORIGINAL
        };
        let moved = MessageChange {
            channel_id: "elsewhere",
            ..ORIGINAL
        };
        let foreign_event = MessageChange {
            guild_id: "foreign",
            ..ORIGINAL
        };
        assert_eq!(check(true, echo, Some(&index)), RouteSkip::MappedEcho);
        assert_eq!(
            check(true, moved, Some(&index)),
            RouteSkip::AmbiguousMapping
        );
        assert_eq!(
            check(true, foreign_event, Some(&index)),
            RouteSkip::ScopeMismatch
        );
        assert_eq!(
            check(false, ORIGINAL, Some(&index)),
            RouteSkip::MessageContentRequired
        );
        assert_eq!(check(true, ORIGINAL, None), RouteSkip::MappingsUnavailable);
        assert_eq!(
            check(true, ORIGINAL, Some(&foreign)),
            RouteSkip::ScopeMismatch
        );
    }
}
