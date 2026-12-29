//! Cost bounds for synthetic Module Studio simulations. These arbitrary integer
//! units have no currency value. No generation, reservation or billing path.
use tjarvis_auth::{
    evaluate_permission, AuthoritySource, PermissionDecisionContext, PermissionDecisionRequest,
    PermissionLevel, PermissionScope,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Model {
    Luna,
    Terra,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Request {
    guild: &'static str,
    actor: &'static str,
    draft: &'static str,
    revision: u64,
    as_of: u64,
    input_bound: u64,
    output_bound: u64,
    include_fallback: bool,
}

// Independently resolved facts, never values supplied by a gallery entry.
#[derive(Clone, Copy)]
struct Access {
    request: Request,
    can_simulate: bool,
    paid_studio: bool,
    enabled: bool,
}

#[derive(Clone, Copy)]
struct Budget {
    guild: &'static str,
    as_of: u64,
    limit: u64,
    used: u64,
    held: u64,
}

#[derive(Clone, Copy)]
struct Weights {
    model: Model,
    as_of: u64,
    input: u64,
    output: u64,
}

#[derive(Debug, PartialEq, Eq)]
struct Estimate {
    luna: u64,
    terra: Option<u64>,
    remaining: u64,
}

fn exactly_one<T>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let first = values.next()?;
    values.next().is_none().then_some(first)
}

// Compare one Luna attempt with an explicitly requested worst case that
// includes one Terra attempt too. Nothing here selects or invokes a provider.
fn estimate(
    trusted_now: u64,
    request: Request,
    decisions: &[Access],
    budgets: &[Budget],
    weights: &[Weights],
) -> Option<Estimate> {
    let [decision] = decisions else { return None };
    if request.as_of != trusted_now
        || decision.request != request
        || !decision.enabled
        || !decision.can_simulate
        || !decision.paid_studio
        || request.revision == 0
        || request.input_bound == 0
        || request.output_bound == 0
        || [request.guild, request.actor, request.draft]
            .iter()
            .any(|s| {
                s.is_empty()
                    || *s == "*"
                    || s.chars()
                        .any(|ch| ch.is_control() || ch.is_whitespace() || ch == ':')
            })
    {
        return None;
    }
    let budget = exactly_one(budgets.iter().filter(|b| b.guild == request.guild))?;
    if budget.as_of != request.as_of {
        return None;
    }
    let available = budget
        .limit
        .checked_sub(budget.used)?
        .checked_sub(budget.held)?;
    let charge = |model| {
        let w = exactly_one(weights.iter().filter(|w| w.model == model))?;
        if w.as_of != request.as_of || w.input == 0 || w.output == 0 {
            return None;
        }
        request
            .input_bound
            .checked_mul(w.input)?
            .checked_add(request.output_bound.checked_mul(w.output)?)
    };
    let luna = charge(Model::Luna)?;
    let terra = if request.include_fallback {
        Some(charge(Model::Terra)?)
    } else {
        None
    };
    let remaining = available
        .checked_sub(luna)?
        .checked_sub(terra.unwrap_or(0))?;
    Some(Estimate {
        luna,
        terra,
        remaining,
    })
}

const NOW: u64 = 12;
const REQUEST: Request = Request {
    guild: "reading-club",
    actor: "fixture-editor",
    draft: "weekly-read",
    revision: 2,
    as_of: NOW,
    input_bound: 4,
    output_bound: 2,
    include_fallback: false,
};
const ACCESS: Access = Access {
    request: REQUEST,
    can_simulate: true,
    paid_studio: true,
    enabled: true,
};
const BUDGET: Budget = Budget {
    guild: REQUEST.guild,
    as_of: REQUEST.as_of,
    limit: 40,
    used: 9,
    held: 5,
};
const LUNA: Weights = Weights {
    model: Model::Luna,
    as_of: REQUEST.as_of,
    input: 2,
    output: 3,
};
const TERRA: Weights = Weights {
    model: Model::Terra,
    as_of: REQUEST.as_of,
    input: 1,
    output: 4,
};

#[test]
fn comparison_accounts_for_both_attempts_and_does_not_consume_the_budget() {
    let request = Request {
        include_fallback: true,
        ..REQUEST
    };
    let access = Access { request, ..ACCESS };
    let other = Budget {
        guild: "second-club",
        limit: 9_999,
        ..BUDGET
    };
    for _ in 0..2 {
        assert_eq!(
            estimate(NOW, REQUEST, &[ACCESS], &[BUDGET, other], &[LUNA]),
            Some(Estimate {
                luna: 14,
                terra: None,
                remaining: 12
            })
        );
        assert_eq!(
            estimate(NOW, request, &[access], &[other, BUDGET], &[TERRA, LUNA]),
            Some(Estimate {
                luna: 14,
                terra: Some(12),
                remaining: 0
            })
        );
    }
    let short = Budget { held: 6, ..BUDGET };
    assert!(estimate(NOW, request, &[access], &[short, other], &[LUNA, TERRA]).is_none());
    assert!(estimate(NOW, request, &[ACCESS], &[BUDGET], &[LUNA, TERRA]).is_none());
    assert!(estimate(NOW, request, &[access], &[BUDGET], &[LUNA]).is_none());
    assert!(estimate(NOW, request, &[access], &[BUDGET], &[TERRA]).is_none());
    assert!(estimate(NOW, request, &[access], &[BUDGET], &[LUNA, TERRA, TERRA]).is_none());
}

#[test]
fn an_entire_replayed_snapshot_stops_at_the_independent_clock() {
    for time in [NOW - 1, NOW + 1] {
        assert!(estimate(time, REQUEST, &[ACCESS], &[BUDGET], &[LUNA]).is_none());
    }
}

#[test]
fn no_cross_guild_or_stale_simulation_approval() {
    let deny =
        |rows: &[Access]| assert!(estimate(NOW, REQUEST, rows, &[BUDGET], &[LUNA]).is_none());
    deny(&[]);
    deny(&[ACCESS, ACCESS]);
    for decision in [
        Access {
            enabled: false,
            ..ACCESS
        },
        Access {
            paid_studio: false,
            ..ACCESS
        },
        Access {
            can_simulate: false,
            ..ACCESS
        },
    ] {
        deny(&[decision]);
        deny(&[ACCESS, decision]);
    }
    for changed in [
        Request {
            guild: "second-club",
            ..REQUEST
        },
        Request {
            actor: "other-editor",
            ..REQUEST
        },
        Request {
            draft: "another-quiz",
            ..REQUEST
        },
        Request {
            revision: 1,
            ..REQUEST
        },
        Request {
            as_of: 11,
            ..REQUEST
        },
        Request {
            input_bound: 3,
            ..REQUEST
        },
        Request {
            output_bound: 1,
            ..REQUEST
        },
    ] {
        deny(&[Access {
            request: changed,
            ..ACCESS
        }]);
    }
}

#[test]
fn no_estimate_for_malformed_inputs_even_when_evidence_matches() {
    for request in [
        Request {
            guild: "*",
            ..REQUEST
        },
        Request {
            actor: " ",
            ..REQUEST
        },
        Request {
            draft: "bad:id",
            ..REQUEST
        },
        Request {
            revision: 0,
            ..REQUEST
        },
        Request {
            input_bound: 0,
            ..REQUEST
        },
        Request {
            output_bound: 0,
            ..REQUEST
        },
    ] {
        let budget = Budget {
            guild: request.guild,
            ..BUDGET
        };
        assert!(estimate(
            NOW,
            request,
            &[Access { request, ..ACCESS }],
            &[budget],
            &[LUNA]
        )
        .is_none());
    }
}

#[test]
fn invalid_or_ambiguous_cost_data_cannot_become_free_capacity() {
    let deny = |budgets: &[Budget], weights: &[Weights]| {
        assert!(estimate(NOW, REQUEST, &[ACCESS], budgets, weights).is_none());
    };
    deny(&[], &[LUNA]);
    deny(&[BUDGET, BUDGET], &[LUNA]);
    deny(
        &[Budget {
            guild: "other",
            ..BUDGET
        }],
        &[LUNA],
    );
    deny(
        &[Budget {
            as_of: 13,
            ..BUDGET
        }],
        &[LUNA],
    );
    deny(
        &[Budget {
            used: u64::MAX,
            ..BUDGET
        }],
        &[LUNA],
    );
    deny(
        &[Budget {
            held: u64::MAX,
            ..BUDGET
        }],
        &[LUNA],
    );
    deny(&[BUDGET], &[]);
    deny(&[BUDGET], &[TERRA]);
    deny(&[BUDGET], &[LUNA, LUNA]);
    for bad in [
        Weights { as_of: 11, ..LUNA },
        Weights { input: 0, ..LUNA },
        Weights { output: 0, ..LUNA },
        Weights {
            input: u64::MAX,
            ..LUNA
        },
        Weights {
            output: u64::MAX,
            ..LUNA
        },
        Weights {
            input: u64::MAX / 4,
            ..LUNA
        },
    ] {
        deny(
            &[Budget {
                limit: u64::MAX,
                ..BUDGET
            }],
            &[bad],
        );
    }
}

#[test]
fn the_real_platform_still_refuses_an_unregistered_studio() {
    let label = "unregistered-studio-fixture";
    assert!(tjarvis_modules::module_definition(label).is_none());
    let context = PermissionDecisionContext {
        authorities: vec![AuthoritySource::Owner],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };
    for requested_level in [
        PermissionLevel::View,
        PermissionLevel::Edit,
        PermissionLevel::Publish,
    ] {
        let decision = evaluate_permission(
            &context,
            PermissionDecisionRequest {
                scope: PermissionScope::Module(label.to_string()),
                requested_level,
            },
        );
        assert!(decision.hard_denied && !decision.granted);
    }
}
