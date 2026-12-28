//! Synthetic, pre-authorized reads only. Neither diagnostic assigns a role,
//! authorizes a write or decides lockdown policy.
use std::time::{Duration, UNIX_EPOCH};

use tjarvis_modules::verification::{
    check_join_rate,
    verified_role::{check_verified_role, AttemptCheck, RoleCheck, VerifiedRoleTarget},
    JoinRate, JoinRateBlock, JoinRateConfig, JoinRateSnapshot,
};

const A: VerifiedRoleTarget<'static> = VerifiedRoleTarget {
    guild_id: "a",
    user_id: "member",
    attempt_id: "attempt",
    verified_role_id: "verified",
};
const PASS: AttemptCheck<'static> = AttemptCheck {
    target: A,
    as_of: UNIX_EPOCH,
    status: "passed",
    current_for_member: true,
};
const ROLE: RoleCheck<'static> = RoleCheck {
    target: A,
    as_of: UNIX_EPOCH,
    module_authorized: true,
    current_member: true,
    can_manage_role: true,
    role_assignable: true,
    target_position: Some(2),
    bot_position: Some(3),
};

#[test]
fn local_join_counts_and_passed_attempts_do_not_supply_role_authority() {
    let b = VerifiedRoleTarget { guild_id: "b", ..A };
    let sample_a = JoinRateSnapshot {
        guild_id: A.guild_id,
        join_rate_window_seconds: 60,
        join_count: 10,
        as_of: UNIX_EPOCH,
        current_and_complete: true,
    };
    let sample_b = JoinRateSnapshot {
        guild_id: b.guild_id,
        join_count: 11,
        ..sample_a
    };
    for (target, local, foreign, expected) in [
        (A, sample_a, sample_b, JoinRate::WithinThreshold),
        (b, sample_b, sample_a, JoinRate::ThresholdExceeded),
    ] {
        let guild = target.guild_id;
        let config = JoinRateConfig {
            guild_id: guild,
            enabled: true,
            join_rate_window_seconds: 60,
            join_rate_threshold: 10,
        };
        let rate = |sample| check_join_rate(guild, config, Some(true), Some(sample), UNIX_EPOCH);
        assert_eq!(rate(local), Ok(expected));
        assert_eq!(rate(foreign), Err(JoinRateBlock::ScopeMismatch));

        let pass = AttemptCheck { target, ..PASS };
        let denied = RoleCheck {
            target,
            module_authorized: false,
            ..ROLE
        };
        let check = |roles: &[RoleCheck<'_>]| {
            check_verified_role(guild, target, UNIX_EPOCH, &[pass], roles)
        };
        assert!(!check(&[]));
        assert!(!check(&[denied]));
    }
    // Identical local identifiers do not make independent checks transferable.
    let pass_b = AttemptCheck { target: b, ..PASS };
    let role_b = RoleCheck { target: b, ..ROLE };
    let for_b = |guild, pass, role| check_verified_role(guild, b, UNIX_EPOCH, &[pass], &[role]);
    assert!(!for_b("a", pass_b, role_b));
    assert!(!for_b("b", PASS, role_b));
    assert!(!for_b("b", pass_b, ROLE));
    assert!(!for_b(
        "b",
        AttemptCheck {
            status: "pending",
            ..pass_b
        },
        role_b
    ));
    let equal = RoleCheck {
        target_position: ROLE.bot_position,
        ..ROLE
    };
    assert!(!check_verified_role("a", A, UNIX_EPOCH, &[PASS], &[equal]));
    assert!(for_b("b", pass_b, role_b));
}

#[test]
fn a_retry_rechecks_expiry_and_the_current_configured_role() {
    assert!(check_verified_role("a", A, UNIX_EPOCH, &[PASS], &[ROLE]));
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let changed = VerifiedRoleTarget {
        verified_role_id: "replacement",
        ..A
    };
    let retry = |attempt, role| check_verified_role("a", changed, now, &[attempt], &[role]);
    let role = RoleCheck {
        target: changed,
        as_of: now,
        ..ROLE
    };
    let pass = AttemptCheck {
        target: changed,
        as_of: now,
        ..PASS
    };
    // Refreshing the timestamp alone cannot rebind either source.
    assert!(!retry(pass, RoleCheck { as_of: now, ..ROLE }));
    for invalid in [
        AttemptCheck { as_of: now, ..PASS },
        AttemptCheck {
            as_of: UNIX_EPOCH,
            ..pass
        },
        AttemptCheck {
            status: "expired",
            ..pass
        },
        AttemptCheck {
            current_for_member: false,
            ..pass
        },
    ] {
        assert!(!retry(invalid, role));
    }
    assert!(!retry(
        pass,
        RoleCheck {
            target_position: role.bot_position,
            ..role
        }
    ));
    // Both sources now independently attest to the replacement role.
    assert!(retry(pass, role));
}
