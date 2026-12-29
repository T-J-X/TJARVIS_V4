//! Synthetic choice metadata only. No Discord messages, reactions or role writes.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::management::{
    reaction_choice::{matches_reaction_choice, ChoiceAccess, ConfiguredChoice, ConfirmedChoice},
    ChannelCheck, ReactionRoleRead, ReactionRoleRef, ReactionRoleReview, ReactionRoleSync,
    RoleCheck,
};

const MEMBER: &str = "member-a";
const FIRST: ReactionRoleRef<'static> = ReactionRoleRef {
    guild_id: "guild-a",
    channel_id: "news",
    role_id: "reader",
};
const SECOND: ReactionRoleRef<'static> = ReactionRoleRef {
    channel_id: "games",
    role_id: "player",
    ..FIRST
};
const REVIEW: ReactionRoleReview<'static> = ReactionRoleReview {
    guild_id: FIRST.guild_id,
    runtime_version: 4,
    attempt_id: "attempt-a",
    references: &[FIRST, SECOND],
};
const CHANNEL: ChannelCheck<'static> = ChannelCheck {
    guild_id: REVIEW.guild_id,
    channel_id: SECOND.channel_id,
    accessible: true,
};
const ROLE: RoleCheck<'static> = RoleCheck {
    guild_id: REVIEW.guild_id,
    role_id: SECOND.role_id,
    position: Some(3),
    manually_assignable: true,
};
const OTHER_ROLE: RoleCheck<'static> = RoleCheck {
    role_id: FIRST.role_id,
    ..ROLE
};
const SYNC: ReactionRoleSync<'static> = ReactionRoleSync {
    guild_id: REVIEW.guild_id,
    current_and_complete: true,
    can_manage_roles: true,
    bot_position: Some(4),
    channels: &[
        CHANNEL,
        ChannelCheck {
            channel_id: FIRST.channel_id,
            ..CHANNEL
        },
    ],
    roles: &[ROLE, OTHER_ROLE],
};
const READ: ReactionRoleRead<'static> = ReactionRoleRead {
    review: REVIEW,
    sync: SYNC,
};
const CHOICE: ConfiguredChoice<'static> = ConfiguredChoice {
    review: REVIEW,
    reference_index: 1,
    reference: SECOND,
    panel_id: "panel-a",
    message_id: "post-a",
    emoji_key: "emoji-a",
};
const ACCESS: ChoiceAccess<'static> = ChoiceAccess {
    choice: CHOICE,
    user_id: MEMBER,
    as_of: UNIX_EPOCH,
    module_enabled: true,
    entitled: true,
    member_authorized: true,
};
const CONFIRMED: ConfirmedChoice<'static> = ConfirmedChoice {
    choice: CHOICE,
    user_id: MEMBER,
    as_of: UNIX_EPOCH,
    confirmed: true,
};

fn check(
    choices: &[ConfiguredChoice<'_>],
    access: &[ChoiceAccess<'_>],
    reads: &[ReactionRoleRead<'_>],
    confirmations: &[ConfirmedChoice<'_>],
) -> bool {
    matches_reaction_choice(
        REVIEW,
        MEMBER,
        UNIX_EPOCH,
        choices,
        access,
        reads,
        confirmations,
    )
}

// Deliberately make all sources agree, even for invalid local references.
fn agreeing(choice: ConfiguredChoice<'_>, user_id: &str, sync: ReactionRoleSync<'_>) -> bool {
    matches_reaction_choice(
        choice.review,
        user_id,
        UNIX_EPOCH,
        &[choice],
        &[ChoiceAccess {
            choice,
            user_id,
            ..ACCESS
        }],
        &[ReactionRoleRead {
            review: choice.review,
            sync,
        }],
        &[ConfirmedChoice {
            choice,
            user_id,
            ..CONFIRMED
        }],
    )
}

#[track_caller]
fn mismatch(change: impl FnOnce(&mut ConfiguredChoice<'static>)) {
    let mut choice = CHOICE;
    change(&mut choice);
    let access = ChoiceAccess { choice, ..ACCESS };
    let observed = ConfirmedChoice {
        choice,
        ..CONFIRMED
    };
    assert!(!check(&[CHOICE], &[ACCESS], &[READ], &[observed]));
    assert!(!check(&[CHOICE], &[access], &[READ], &[CONFIRMED]));
    assert!(!check(&[CHOICE], &[access], &[READ], &[observed]));
}

#[test]
fn a_selection_is_bound_to_one_member_panel_message_emoji_and_role() {
    assert!(check(&[CHOICE], &[ACCESS], &[READ], &[CONFIRMED]));
    mismatch(|c| c.panel_id = "panel-b");
    mismatch(|c| c.message_id = "post-b");
    mismatch(|c| c.emoji_key = "emoji-A");
    mismatch(|c| c.reference.channel_id = FIRST.channel_id);
    mismatch(|c| c.reference.role_id = FIRST.role_id);
    mismatch(|c| c.reference.guild_id = "guild-b");
    mismatch(|c| c.review.guild_id = "guild-b");
    mismatch(|c| c.review.runtime_version += 1);
    // An alternative, individually healthy choice cannot replace this one.
    mismatch(|c| {
        c.reference = FIRST;
        c.reference_index = 0;
    });
    let access = ChoiceAccess {
        user_id: "member-b",
        ..ACCESS
    };
    let observed = ConfirmedChoice {
        user_id: "member-b",
        ..CONFIRMED
    };
    assert!(!check(&[CHOICE], &[access], &[READ], &[CONFIRMED]));
    assert!(!check(&[CHOICE], &[ACCESS], &[READ], &[observed]));
    assert!(!check(&[CHOICE], &[access], &[READ], &[observed]));
}

#[test]
fn a_clear_role_cannot_resolve_missing_or_competing_evidence() {
    let other = ConfiguredChoice {
        reference: FIRST,
        reference_index: 0,
        ..CHOICE
    };
    for choices in [
        &[][..],
        &[CHOICE, CHOICE],
        &[CHOICE, other],
        &[other, CHOICE],
    ] {
        assert!(!check(choices, &[ACCESS], &[READ], &[CONFIRMED]));
    }
    let denied = ChoiceAccess {
        member_authorized: false,
        ..ACCESS
    };
    for access in [
        &[][..],
        &[ACCESS, ACCESS],
        &[ACCESS, denied],
        &[denied, ACCESS],
    ] {
        assert!(!check(&[CHOICE], access, &[READ], &[CONFIRMED]));
    }
    let withdrawn = ConfirmedChoice {
        confirmed: false,
        ..CONFIRMED
    };
    for confirmations in [
        &[][..],
        &[withdrawn],
        &[CONFIRMED, CONFIRMED],
        &[withdrawn, CONFIRMED],
        &[CONFIRMED, withdrawn],
    ] {
        assert!(!check(&[CHOICE], &[ACCESS], &[READ], confirmations));
    }
    for reads in [&[][..], &[READ, READ]] {
        assert!(!check(&[CHOICE], &[ACCESS], reads, &[CONFIRMED]));
    }
}

#[test]
fn retrying_at_the_same_instant_still_requires_a_new_attempt() {
    let retry = ReactionRoleReview {
        attempt_id: "attempt-b",
        ..REVIEW
    };
    let choice = ConfiguredChoice {
        review: retry,
        ..CHOICE
    };
    let decision = ChoiceAccess { choice, ..ACCESS };
    let observed = ConfirmedChoice {
        choice,
        ..CONFIRMED
    };
    let fresh = ReactionRoleRead {
        review: retry,
        ..READ
    };
    let compare = |cfg, access, read, confirmation| {
        matches_reaction_choice(
            retry,
            MEMBER,
            UNIX_EPOCH,
            &[cfg],
            &[access],
            &[read],
            &[confirmation],
        )
    };
    assert!(compare(choice, decision, fresh, observed));
    assert!(!compare(CHOICE, ACCESS, fresh, CONFIRMED));
    assert!(!compare(choice, ACCESS, fresh, observed));
    assert!(!compare(choice, decision, READ, observed));
    assert!(!compare(choice, decision, fresh, CONFIRMED));
}

#[test]
fn both_observations_must_be_current_at_the_independent_evaluation_instant() {
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let next = now + Duration::from_secs(1);
    for (access_time, observed_time, matches) in [
        (UNIX_EPOCH, UNIX_EPOCH, false),
        (UNIX_EPOCH, now, false),
        (now, UNIX_EPOCH, false),
        (next, now, false),
        (now, next, false),
        (now, now, true),
    ] {
        let access = ChoiceAccess {
            as_of: access_time,
            ..ACCESS
        };
        let observed = ConfirmedChoice {
            as_of: observed_time,
            ..CONFIRMED
        };
        assert_eq!(
            matches_reaction_choice(
                REVIEW,
                MEMBER,
                now,
                &[CHOICE],
                &[access],
                &[READ],
                &[observed]
            ),
            matches
        );
    }
}

#[test]
fn module_member_channel_and_bot_access_can_be_revoked_independently() {
    let denied = |decision| !check(&[CHOICE], &[decision], &[READ], &[CONFIRMED]);
    assert!(denied(ChoiceAccess {
        module_enabled: false,
        ..ACCESS
    }));
    assert!(denied(ChoiceAccess {
        entitled: false,
        ..ACCESS
    }));
    assert!(denied(ChoiceAccess {
        member_authorized: false,
        ..ACCESS
    }));
    let hidden = [
        ChannelCheck {
            accessible: false,
            ..CHANNEL
        },
        SYNC.channels[1],
    ];
    let blocked = |sync| !agreeing(CHOICE, MEMBER, sync);
    assert!(blocked(ReactionRoleSync {
        channels: &hidden,
        ..SYNC
    }));
    assert!(blocked(ReactionRoleSync {
        channels: &SYNC.channels[1..],
        ..SYNC
    }));
    assert!(blocked(ReactionRoleSync {
        can_manage_roles: false,
        ..SYNC
    }));
    assert!(blocked(ReactionRoleSync {
        current_and_complete: false,
        ..SYNC
    }));
    assert!(blocked(ReactionRoleSync {
        guild_id: "guild-b",
        ..SYNC
    }));
}

#[test]
fn the_exact_role_must_still_be_assignable_and_below_the_bot() {
    assert!(agreeing(CHOICE, MEMBER, SYNC));
    let blocked =
        |roles: &[RoleCheck<'_>]| !agreeing(CHOICE, MEMBER, ReactionRoleSync { roles, ..SYNC });
    assert!(blocked(&[OTHER_ROLE]));
    assert!(blocked(&[ROLE, OTHER_ROLE, ROLE]));
    let rejected = |role| blocked(&[OTHER_ROLE, role]);
    assert!(rejected(RoleCheck {
        manually_assignable: false,
        ..ROLE
    }));
    assert!(rejected(RoleCheck {
        guild_id: "guild-b",
        ..ROLE
    }));
    for position in [None, SYNC.bot_position, Some(5)] {
        assert!(rejected(RoleCheck { position, ..ROLE }));
    }
    let missing_bot = ReactionRoleSync {
        bot_position: None,
        ..SYNC
    };
    assert!(!agreeing(CHOICE, MEMBER, missing_bot));

    // Even if the sync incorrectly labels the default role assignable.
    let default = ReactionRoleRef {
        role_id: REVIEW.guild_id,
        ..SECOND
    };
    let refs = [FIRST, default];
    let roles = [
        OTHER_ROLE,
        RoleCheck {
            role_id: default.role_id,
            ..ROLE
        },
    ];
    let review = ReactionRoleReview {
        references: &refs,
        ..REVIEW
    };
    let choice = ConfiguredChoice {
        reference: default,
        review,
        ..CHOICE
    };
    let sync = ReactionRoleSync {
        roles: &roles,
        ..SYNC
    };
    assert!(!agreeing(choice, MEMBER, sync));
}

#[test]
fn matching_invalid_keys_and_misplaced_references_are_not_a_choice() {
    for bad in [
        "",
        "*",
        "a:b",
        "id ",
        "a\0b",
        "a\u{a0}b",
        "a*",
        "@everyone",
        "<@42>",
        "a,b",
    ] {
        assert!(!agreeing(CHOICE, bad, SYNC));
        for choice in [
            ConfiguredChoice {
                panel_id: bad,
                ..CHOICE
            },
            ConfiguredChoice {
                message_id: bad,
                ..CHOICE
            },
            ConfiguredChoice {
                emoji_key: bad,
                ..CHOICE
            },
        ] {
            assert!(!agreeing(choice, MEMBER, SYNC));
        }
    }
    for reference_index in [0, usize::MAX] {
        let choice = ConfiguredChoice {
            reference_index,
            ..CHOICE
        };
        assert!(!agreeing(choice, MEMBER, SYNC));
    }
    let swapped = ConfiguredChoice {
        reference: FIRST,
        ..CHOICE
    };
    assert!(!agreeing(swapped, MEMBER, SYNC));
    let last = i64::MAX as u64;
    for (runtime_version, valid) in [(0, false), (last, true), (last + 1, false)] {
        let review = ReactionRoleReview {
            runtime_version,
            ..REVIEW
        };
        assert_eq!(
            agreeing(ConfiguredChoice { review, ..CHOICE }, MEMBER, SYNC),
            valid
        );
    }
}
