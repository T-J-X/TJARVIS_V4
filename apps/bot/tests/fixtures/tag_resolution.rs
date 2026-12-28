//! A synthetic routed message supplies identifiers only. Separate fixtures
//! confirm content availability, the parsed key, identity and role access.
//! No parsing, templates or sends.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    exercise, frame, json, plan, rows, scoped, CompiledRuntimeConfig, Event, Excluded,
    InvalidScope, Subscribed, Unsupported,
};
use tjarvis_modules::tags::{resolve_tag, Invocation, TagAccess, TagMetadata, TagRef};

const MODULE: &str = "tags-and-canned-responses";
const KEY: &str = "binding";
const USER: &str = "fixture";

fn message(guild: &str) -> Event {
    frame(
        "MESSAGE_CREATE",
        json!({"guild_id":guild,"channel_id":"board","id":"trigger"}),
    )
}

fn live(guild_id: &'static str, as_of: SystemTime) -> (TagAccess<'static>, TagMetadata<'static>) {
    let target = TagRef {
        guild_id,
        tag_id: "tag",
        revision: "current",
    };
    let invocation = Invocation {
        guild_id,
        channel_id: "board",
        message_id: "trigger",
        key: KEY,
    };
    let grant = TagAccess {
        invocation,
        user_id: USER,
        target,
        as_of,
        authorized: true,
        roles_satisfied: true,
        content_available: true,
    };
    let binding = TagMetadata {
        guild_id,
        key: KEY,
        target: Some(target),
        as_of,
        live: true,
    };
    (grant, binding)
}

#[derive(PartialEq, Eq)]
enum Observation {
    NoLookup,
    NoMatch,
    Matched,
}
use Observation::*;

#[track_caller]
fn check(
    config: &CompiledRuntimeConfig,
    event: &Event,
    now: SystemTime,
    access: &[TagAccess<'static>],
    bindings: &[TagMetadata<'static>],
    expected: Observation,
) {
    // A valid subscription alone never selects an alias or grants role access.
    exercise(config, MODULE, event, &config.guild_id, Subscribed);
    let invocation = Invocation {
        guild_id: event.guild_id.as_deref().unwrap(),
        channel_id: event.payload["channel_id"].as_str().unwrap(),
        message_id: event.payload["id"].as_str().unwrap(),
        key: KEY,
    };
    check_resolution(
        &config.guild_id,
        USER,
        invocation,
        now,
        access,
        bindings,
        expected,
    );
}

#[track_caller]
fn check_resolution(
    trusted_guild: &str,
    authenticated_user: &str,
    invocation: Invocation<'_>,
    now: SystemTime,
    access: &[TagAccess<'_>],
    bindings: &[TagMetadata<'_>],
    expected: Observation,
) {
    let mut queried = false;
    let result = resolve_tag(
        trusted_guild,
        authenticated_user,
        invocation,
        access,
        now,
        |request| {
            assert!(request == invocation);
            queried = true;
            bindings
        },
    );
    assert!(queried == (expected != NoLookup));
    assert!(result.is_some() == (expected == Matched));
    if let Some(hit) = result {
        assert!(hit.matches(access[0].target));
    }
}

#[test]
fn deleting_one_binding_does_not_fall_back_to_another_guild_or_disable_its_tag() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let first = message("a");
    let second = message("b");
    let (original, initial) = live("a", UNIX_EPOCH);
    check(&a, &first, UNIX_EPOCH, &[original], &[initial], Matched);
    let (before, existing) = live("b", UNIX_EPOCH);
    check(&b, &second, UNIX_EPOCH, &[before], &[existing], Matched);
    let later = UNIX_EPOCH + Duration::from_secs(1);
    let (local, refreshed) = live("a", later);
    // Fresh metadata cannot revive an earlier access decision.
    check(&a, &first, later, &[original], &[refreshed], NoLookup);
    check(&a, &first, later, &[local], &[refreshed], Matched);
    let deleted = TagMetadata {
        live: false,
        ..refreshed
    };
    let (other, current) = live("b", later);
    for rows in [&[deleted][..], &[current], &[deleted, current], &[initial]] {
        check(&a, &first, later, &[local], rows, NoMatch);
    }
    check(&a, &first, later, &[other], &[current], NoLookup);
    check(&b, &second, later, &[other], &[current], Matched);
    exercise(&b, MODULE, &first, "b", InvalidScope);
}

#[test]
fn changing_one_actor_or_invocation_field_stops_before_lookup() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let local = message("a");
    let (grant, binding) = live("a", UNIX_EPOCH);
    let call = grant.invocation;
    check(&a, &local, UNIX_EPOCH, &[grant], &[binding], Matched);
    for invocation in [
        Invocation {
            guild_id: "b",
            ..call
        },
        Invocation {
            channel_id: "other",
            ..call
        },
        Invocation {
            message_id: "another",
            ..call
        },
        Invocation {
            key: "Binding",
            ..call
        },
    ] {
        let changed = TagAccess {
            invocation,
            ..grant
        };
        check(&a, &local, UNIX_EPOCH, &[changed], &[binding], NoLookup);
    }
    let other_user = TagAccess {
        user_id: "second",
        ..grant
    };
    check(&a, &local, UNIX_EPOCH, &[other_user], &[binding], NoLookup);
    check_resolution(
        &a.guild_id,
        "second",
        call,
        UNIX_EPOCH,
        &[grant],
        &[binding],
        NoLookup,
    );

    // Even a complete valid B invocation and current B binding cannot
    // authorize lookup under A's independently selected guild.
    let b = plan(rows("b", 1, "live", &["active"]));
    let (foreign, current) = live("b", UNIX_EPOCH);
    check(
        &b,
        &message("b"),
        UNIX_EPOCH,
        &[foreign],
        &[current],
        Matched,
    );
    // Repeat with A's target to isolate the invocation guild check.
    let local_target = TagAccess {
        target: grant.target,
        ..foreign
    };
    for (access, row) in [(foreign, current), (local_target, binding)] {
        check_resolution(
            &a.guild_id,
            USER,
            foreign.invocation,
            UNIX_EPOCH,
            &[access],
            &[row],
            NoLookup,
        );
    }
    let changed = TagAccess {
        target: foreign.target,
        ..grant
    };
    check(&a, &local, UNIX_EPOCH, &[changed], &[binding], NoLookup);
}

#[test]
fn revoked_access_stops_before_metadata_and_bad_aliases_never_select_a_revision() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let event = message("a");
    for denied in [
        plan(input),
        plan(rows("a", 2, "disabled", &["active"])),
        plan(rows("a", 3, "live", &["expired"])),
    ] {
        exercise(&denied, MODULE, &event, "a", Excluded);
    }
    for wire in [
        "INTERACTION_CREATE",
        "MESSAGE_UPDATE",
        "MESSAGE_DELETE",
        "MESSAGE_REACTION_ADD",
    ] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", Excluded);
    }
    exercise(
        &active,
        MODULE,
        &scoped("GUILD_ROLE_DELETE", "a"),
        "a",
        Unsupported,
    );

    let (grant, binding) = live("a", UNIX_EPOCH);
    let denied = TagAccess {
        authorized: false,
        ..grant
    };
    let revoked = TagAccess {
        roles_satisfied: false,
        ..grant
    };
    let unavailable = TagAccess {
        content_available: false,
        ..grant
    };
    for grants in [
        &[denied][..],
        &[],
        &[revoked],
        &[unavailable],
        &[grant, grant],
    ] {
        check(&active, &event, UNIX_EPOCH, grants, &[binding], NoLookup);
    }
    let dangling = TagMetadata {
        target: None,
        ..binding
    };
    let wrong_alias = TagMetadata {
        key: "other-binding",
        ..binding
    };
    let wrong_guild = TagMetadata {
        guild_id: "b",
        ..binding
    };
    let stale = TagMetadata {
        target: Some(TagRef {
            revision: "prior",
            ..grant.target
        }),
        ..binding
    };
    for bindings in [
        &[dangling][..],
        &[wrong_guild],
        &[wrong_alias],
        &[stale],
        &[binding, binding],
        &[binding, stale],
    ] {
        check(&active, &event, UNIX_EPOCH, &[grant], bindings, NoMatch);
    }
}
