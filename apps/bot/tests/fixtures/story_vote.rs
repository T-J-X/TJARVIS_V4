//! Synthetic participation in one bounded batch. The caller resolves the
//! chapter revision, reaction reference and participant eligibility separately.
//! No content, scoring, publication or cross-batch replay claim.
use std::time::{Duration, UNIX_EPOCH};

use super::{
    exercise, frame, json, plan, rows, scoped, CompiledRuntimeConfig, Event, Excluded,
    InvalidScope, RawGatewayEvent, Subscribed, Unsupported,
};
use tjarvis_modules::story::{
    count_participants, preview_chapter_participation, ChapterScope, Contribution, Reaction,
    ReactionAdd, ReactionCheck, VotingSnapshot,
};

const MODULE: &str = "collaborative-story";
const ADD: &str = "MESSAGE_REACTION_ADD";
const CREATE: &str = "MESSAGE_CREATE";
const TARGET: Contribution<'static> = Contribution {
    guild_id: "a",
    story_id: "story",
    chapter_id: "chapter",
    channel_id: "board",
    message_id: "post",
    revision_id: "current",
};
const FIRST: Reaction<'static> = Reaction {
    contribution: TARGET,
    participant_id: "one",
    reaction_ref: "resolved",
};
const VERIFIED: ReactionCheck<'static> = ReactionCheck {
    reaction: FIRST,
    as_of: UNIX_EPOCH,
    participant_eligible: true,
    reaction_accepted: true,
};

fn add(row: Reaction<'_>, sequence: u64) -> Event {
    let target = row.contribution;
    let raw = json!({
        "op":0, "t":ADD, "s":sequence,
        "d":{"guild_id":target.guild_id, "channel_id":target.channel_id,
             "message_id":target.message_id, "user_id":row.participant_id}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn routed<'a>(
    config: &CompiledRuntimeConfig,
    event: &Event,
    observed: Reaction<'a>,
    checks: &'a [ReactionCheck<'a>],
) -> Option<ReactionAdd<'a>> {
    // The catalogue probe tests the synthetic capability gate on each route.
    exercise(config, MODULE, event, &config.guild_id, Subscribed);
    if event.event_type.as_str() != ADD {
        return None;
    }
    let target = observed.contribution;
    assert!(event.guild_id.as_deref() == Some(target.guild_id));
    assert!(event.payload["channel_id"].as_str() == Some(target.channel_id));
    assert!(event.payload["message_id"].as_str() == Some(target.message_id));
    assert!(event.payload["user_id"].as_str() == Some(observed.participant_id));
    Some(ReactionAdd { observed, checks })
}

fn snapshot<'a>(
    contribution: Contribution<'a>,
    additions: &'a [ReactionAdd<'a>],
) -> VotingSnapshot<'a> {
    VotingSnapshot {
        contribution,
        as_of: UNIX_EPOCH,
        validated: true,
        visible_for_voting: true,
        voting_open: true,
        reactions_intent: true,
        complete: true,
        additions,
    }
}

fn local(rows: &[ReactionAdd<'_>]) -> Option<usize> {
    count_participants("a", TARGET, UNIX_EPOCH, &[snapshot(TARGET, rows)])
}

#[test]
fn independently_compiled_routes_never_turn_a_create_edit_or_removal_into_a_vote() {
    let input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    let reaction = add(FIRST, 17);
    let message = frame(CREATE, reaction.payload.clone());
    assert!(routed(&active, &message, FIRST, &[VERIFIED]).is_none());
    for (wire, off, on) in [(CREATE, &message, &reaction), (ADD, &reaction, &message)] {
        let mut selected = input.clone();
        let key = format!("route:{wire}");
        selected
            .module_settings
            .iter_mut()
            .find(|setting| setting.module_id == MODULE && setting.setting_key == key)
            .unwrap()
            .setting_value = "false".into();
        let config = plan(selected);
        exercise(&config, MODULE, off, "a", Excluded);
        exercise(&config, MODULE, on, "a", Subscribed);
    }
    let mut missing = input;
    missing
        .entitlements
        .retain(|grant| grant.module_id != MODULE);
    for denied in [
        plan(missing),
        plan(rows("a", 2, "live", &["expired"])),
        plan(rows("a", 3, "disabled", &["active"])),
    ] {
        for event in [&message, &reaction] {
            exercise(&denied, MODULE, event, "a", Excluded);
        }
    }
    for wire in ["MESSAGE_UPDATE", "MESSAGE_DELETE", "INTERACTION_CREATE"] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", Excluded);
    }
    for wire in ["MESSAGE_REACTION_REMOVE", "MESSAGE_REACTION_REMOVE_ALL"] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", Unsupported);
    }
}

#[test]
fn replay_needs_its_own_current_matching_decision_before_counting_once() {
    let config = plan(rows("a", 1, "live", &["active"]));
    let first = add(FIRST, 17);
    let retry = add(FIRST, 18);
    assert_ne!(first.dedupe_key, retry.dedupe_key);
    let another = Reaction {
        participant_id: "two",
        ..FIRST
    };
    let checks = [ReactionCheck {
        reaction: another,
        ..VERIFIED
    }];
    let verified = [VERIFIED];
    let batch = [
        routed(&config, &first, FIRST, &verified).unwrap(),
        routed(&config, &retry, FIRST, &verified).unwrap(),
        routed(&config, &add(another, 19), another, &checks).unwrap(),
    ];
    assert_eq!(local(&batch[..2]), Some(1));
    assert_eq!(local(&batch), Some(2));
    let unresolved = routed(&config, &retry, FIRST, &[]).unwrap();
    assert_eq!(local(&[batch[0], unresolved, batch[2]]), None);
    let stale = UNIX_EPOCH - Duration::from_secs(1);
    for denied in [
        ReactionCheck {
            participant_eligible: false,
            ..VERIFIED
        },
        ReactionCheck {
            reaction_accepted: false,
            ..VERIFIED
        },
        ReactionCheck {
            as_of: stale,
            ..VERIFIED
        },
        ReactionCheck {
            reaction: Reaction {
                reaction_ref: "different",
                ..FIRST
            },
            ..VERIFIED
        },
    ] {
        let checks = [denied];
        let replay = routed(&config, &retry, FIRST, &checks).unwrap();
        assert_eq!(local(&[batch[0], replay, batch[2]]), None);
    }
    let current = snapshot(TARGET, &batch);
    for withheld in [
        VotingSnapshot {
            reactions_intent: false,
            ..current
        },
        VotingSnapshot {
            complete: false,
            ..current
        },
        VotingSnapshot {
            visible_for_voting: false,
            ..current
        },
        VotingSnapshot {
            as_of: stale,
            ..current
        },
    ] {
        assert_eq!(
            count_participants("a", TARGET, UNIX_EPOCH, &[withheld]),
            None
        );
    }
}

#[test]
fn a_new_chapter_revision_or_foreign_addition_invalidates_the_pinned_batch() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let verified = [VERIFIED];
    let first = routed(&a, &add(FIRST, 17), FIRST, &verified).unwrap();
    for changed in [
        Contribution {
            chapter_id: "previous",
            ..TARGET
        },
        Contribution {
            revision_id: "prior",
            ..TARGET
        },
        Contribution {
            channel_id: "other",
            ..TARGET
        },
        Contribution {
            message_id: "other",
            ..TARGET
        },
        Contribution {
            guild_id: "b",
            ..TARGET
        },
    ] {
        let other = Reaction {
            contribution: changed,
            ..FIRST
        };
        let checks = [ReactionCheck {
            reaction: other,
            ..VERIFIED
        }];
        let event = add(other, 18);
        let config = if changed.guild_id == "b" {
            exercise(&a, MODULE, &event, "a", InvalidScope);
            &b
        } else {
            &a
        };
        let row = routed(config, &event, other, &checks).unwrap();
        assert_eq!(local(&[first, row]), None);
        let rows = [row];
        let independent = snapshot(changed, &rows);
        assert_eq!(
            count_participants("a", TARGET, UNIX_EPOCH, &[independent]),
            None
        );
        if changed.guild_id == "b" {
            assert_eq!(
                count_participants("a", changed, UNIX_EPOCH, &[independent]),
                None
            );
        }
        // Positive control in a separate batch that independently selected
        // this exact target and revision as current.
        assert_eq!(
            count_participants(&config.guild_id, changed, UNIX_EPOCH, &[independent]),
            Some(1)
        );
    }
}

#[test]
fn overlapping_routed_votes_require_every_chapter_post_and_replay_to_be_current() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let chapter = ChapterScope {
        guild_id: &a.guild_id,
        story_id: "story",
        chapter_id: "chapter",
        channel_id: "board",
        as_of: UNIX_EPOCH,
    };
    let next = Contribution {
        message_id: "next",
        ..TARGET
    };
    let shared = Reaction {
        contribution: next,
        ..FIRST
    };
    let reactions = [
        FIRST,
        Reaction {
            participant_id: "two",
            ..FIRST
        },
        Reaction {
            participant_id: "three",
            ..shared
        },
        shared,
        shared,
    ];
    let checks = reactions.map(|reaction| {
        [ReactionCheck {
            reaction,
            ..VERIFIED
        }]
    });
    let additions: Vec<_> = reactions
        .into_iter()
        .zip(&checks)
        .zip(17..)
        .map(|((reaction, checks), sequence)| {
            routed(&a, &add(reaction, sequence), reaction, checks).unwrap()
        })
        .collect();

    let first = snapshot(TARGET, &additions[..2]);
    let second = snapshot(next, &additions[2..]);
    let pins = [TARGET, next];
    let preview =
        |items: &[VotingSnapshot<'_>]| preview_chapter_participation(chapter, Some(&pins), items);
    // Each post has two voters. The shared voter and replay add no extra count.
    assert_eq!(preview(&[second, first]), Some(3));
    assert_eq!(preview(&[first]), None);
    let hidden = VotingSnapshot {
        visible_for_voting: false,
        ..second
    };
    assert_eq!(preview(&[first, hidden]), None);

    // Both snapshots are fresh. Only the final replay's decision has expired.
    let stale = [ReactionCheck {
        reaction: shared,
        as_of: UNIX_EPOCH - Duration::from_secs(1),
        ..VERIFIED
    }];
    let replay = routed(&a, &add(shared, 21), shared, &stale).unwrap();
    let with_stale_replay = [additions[2], additions[3], replay];
    assert_eq!(preview(&[first, snapshot(next, &with_stale_replay)]), None);

    // A separately routed and valid post in B reuses the same local references.
    let other = Contribution {
        guild_id: "b",
        ..next
    };
    let foreign = Reaction {
        contribution: other,
        ..shared
    };
    let verified = [ReactionCheck {
        reaction: foreign,
        ..VERIFIED
    }];
    let batch = [routed(&b, &add(foreign, 21), foreign, &verified).unwrap()];
    let independent = snapshot(other, &batch);
    let local = ChapterScope {
        guild_id: &b.guild_id,
        ..chapter
    };
    assert_eq!(
        preview_chapter_participation(local, Some(&[other]), &[independent]),
        Some(1)
    );
    assert_eq!(preview(&[first, independent]), None);
    assert_eq!(
        preview_chapter_participation(chapter, Some(&[TARGET, other]), &[first, independent]),
        None
    );
    assert_eq!(preview(&[first, second]), Some(3));
}
