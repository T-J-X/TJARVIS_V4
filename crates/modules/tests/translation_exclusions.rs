//! Synthetic metadata only. The continuation counts deferred reads without
//! constructing a message body or contacting a translator.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    channel_preview::{ChannelInventory, ChannelRead, MeshRead},
    exclusions::{
        guard_mesh_target, AuthorRoles, Authorization, Decision, MeshCheck, OptOut, Scope,
        Subject::{Channel, Role, User},
    },
    single_route::RouteSnapshot,
    MeshNode, MeshTarget, MessageCreate,
};

const SOURCE: MessageCreate<'static> = MessageCreate {
    guild_id: "guild-a",
    channel_id: "source",
    message_id: "original",
};
const FRENCH: MeshTarget<'static> = MeshTarget {
    guild_id: SOURCE.guild_id,
    mesh_id: "mesh-a",
    source_channel_id: SOURCE.channel_id,
    source_message_id: SOURCE.message_id,
    source_language: "en",
    target_channel_id: "french",
    target_language: "fr",
};
const GERMAN: MeshTarget<'static> = MeshTarget {
    target_channel_id: "german",
    target_language: "de",
    ..FRENCH
};

struct Facts {
    access: Authorization<'static>,
    roles: AuthorRoles<'static>,
    decisions: [OptOut<'static>; 5],
}

impl Facts {
    fn new(target: MeshTarget<'static>, author_id: &'static str) -> Self {
        let scope = Scope {
            as_of: UNIX_EPOCH,
            target,
            author_id,
        };
        Self {
            access: Authorization {
                scope,
                authorized: true,
                message_content_confirmed: true,
            },
            roles: AuthorRoles {
                scope,
                role_ids: &["member", "helper"],
            },
            decisions: [
                Channel(target.source_channel_id),
                Channel(target.target_channel_id),
                User(author_id),
                Role("helper"),
                Role("member"),
            ]
            .map(|subject| OptOut {
                scope,
                subject,
                opted_out: false,
            }),
        }
    }

    fn check(&self) -> MeshCheck<'_> {
        MeshCheck {
            source: SOURCE,
            target: self.access.scope.target,
            author_id: self.access.scope.author_id,
            authorizations: Some(std::slice::from_ref(&self.access)),
            roles: Some(std::slice::from_ref(&self.roles)),
            observations: Some(&self.decisions),
        }
    }
}

#[track_caller]
fn verify(check: MeshCheck<'_>, expected: Decision) {
    let nodes = [
        ("source", "en"),
        ("french", "fr"),
        ("german", "de"),
        ("hidden", "fr"),
    ]
    .map(|(channel_id, language)| MeshNode {
        guild_id: SOURCE.guild_id,
        mesh_id: FRENCH.mesh_id,
        channel_id,
        language,
        enabled: true,
    });
    let sync = nodes.map(|node| ChannelRead {
        guild_id: node.guild_id,
        channel_id: node.channel_id,
        as_of: UNIX_EPOCH,
        visible: Some(node.channel_id != "hidden"),
    });
    let mappings = RouteSnapshot::new(SOURCE.guild_id, &[]).unwrap();
    let mut reads = 0;
    let result = guard_mesh_target(
        SOURCE.guild_id,
        UNIX_EPOCH,
        check,
        Some(MeshRead {
            mesh_id: FRENCH.mesh_id,
            as_of: UNIX_EPOCH,
            nodes: &nodes,
            mappings: &mappings,
        }),
        Some(ChannelInventory {
            guild_id: SOURCE.guild_id,
            as_of: UNIX_EPOCH,
            channels: &sync,
        }),
        |target| {
            assert_eq!(target, check.target);
            reads += 1;
        },
    );
    assert_eq!(result, expected);
    assert_eq!(reads, usize::from(expected == Decision::Clear));
}

#[track_caller]
fn withheld(check: MeshCheck<'_>) {
    verify(check, Decision::Withheld);
}

#[test]
fn each_opt_out_blocks_the_read_without_substituting_a_sibling() {
    let mut french = Facts::new(FRENCH, "author");
    let german = Facts::new(GERMAN, "author");
    verify(french.check(), Decision::Clear);
    for denied in french.decisions {
        let mut rows = french.decisions.map(|row| OptOut {
            opted_out: row.subject == denied.subject,
            ..row
        });
        rows.reverse();
        let sample = MeshCheck {
            observations: Some(&rows),
            ..french.check()
        };
        verify(sample, Decision::Excluded);
    }
    french.decisions[1].opted_out = true;
    verify(french.check(), Decision::Excluded);
    verify(german.check(), Decision::Clear);

    // Same author and role IDs. No result from a sibling edge is reusable.
    french.decisions[2] = german.decisions[2];
    withheld(french.check());
    withheld(MeshCheck {
        target: FRENCH,
        ..german.check()
    });
}

#[test]
fn absent_or_duplicate_evidence_withholds_even_the_reason() {
    let f = Facts::new(FRENCH, "author");
    let check = f.check();
    for authorizations in [None, Some(&[f.access, f.access][..])] {
        withheld(MeshCheck {
            authorizations,
            ..check
        });
    }
    for roles in [None, Some(&[][..]), Some(&[f.roles, f.roles][..])] {
        withheld(MeshCheck { roles, ..check });
    }
    for observations in [None, Some(&[][..]), Some(&f.decisions[..4])] {
        withheld(MeshCheck {
            observations,
            ..check
        });
    }
    let ambiguous = |rows: &[OptOut<'_>]| {
        withheld(MeshCheck {
            observations: Some(rows),
            ..check
        });
    };
    let mut rows = f.decisions;
    rows[4] = rows[3];
    ambiguous(&rows);
    rows[4].opted_out = true;
    ambiguous(&rows);
    rows.reverse();
    ambiguous(&rows);

    // Only an independently confirmed empty membership can omit role rows.
    let empty = AuthorRoles {
        role_ids: &[],
        ..f.roles
    };
    let no_roles = MeshCheck {
        roles: Some(std::slice::from_ref(&empty)),
        observations: Some(&f.decisions[..3]),
        ..check
    };
    verify(no_roles, Decision::Clear);
    withheld(MeshCheck {
        roles: None,
        ..no_roles
    });
}

#[test]
fn require_independent_authorization_and_exact_current_author_membership() {
    let f = Facts::new(FRENCH, "author");
    let other = Facts::new(FRENCH, "another");
    let check = f.check();
    let stale = Scope {
        as_of: UNIX_EPOCH - Duration::from_secs(1),
        ..f.roles.scope
    };
    for access in [
        Authorization {
            authorized: false,
            ..f.access
        },
        Authorization {
            message_content_confirmed: false,
            ..f.access
        },
        Authorization {
            scope: stale,
            ..f.access
        },
        other.access,
    ] {
        withheld(MeshCheck {
            authorizations: Some(&[access]),
            ..check
        });
    }
    for read in [
        other.roles,
        AuthorRoles {
            scope: stale,
            ..f.roles
        },
        AuthorRoles {
            role_ids: &["member", "member"],
            ..f.roles
        },
        AuthorRoles {
            role_ids: &["member", "visitor"],
            ..f.roles
        },
    ] {
        withheld(MeshCheck {
            roles: Some(&[read]),
            ..check
        });
    }
    let mut rows = f.decisions;
    rows[2].scope = stale;
    withheld(MeshCheck {
        observations: Some(&rows),
        ..check
    });
    withheld(MeshCheck {
        author_id: "another",
        ..check
    });
    withheld(MeshCheck {
        observations: Some(&other.decisions),
        ..check
    });
}

#[test]
fn matching_evidence_cannot_rescue_a_wrong_message_hidden_channel_or_malformed_id() {
    let f = Facts::new(FRENCH, "author");
    for source in [
        MessageCreate {
            guild_id: "guild-b",
            ..SOURCE
        },
        MessageCreate {
            channel_id: "german",
            ..SOURCE
        },
        MessageCreate {
            message_id: "another",
            ..SOURCE
        },
    ] {
        withheld(MeshCheck {
            source,
            ..f.check()
        });
    }
    for target in [
        MeshTarget {
            guild_id: "guild-b",
            ..FRENCH
        },
        MeshTarget {
            target_channel_id: "hidden",
            ..FRENCH
        },
        MeshTarget {
            target_language: "de",
            ..FRENCH
        },
    ] {
        withheld(Facts::new(target, "author").check());
    }
    for id in ["", "*", "padded ", "x:y", "x\ny", "<@&role>"] {
        withheld(Facts::new(FRENCH, id).check());
        let mut rows = f.decisions;
        rows[3].subject = Role(id);
        let ids = ["member", id];
        let roles = AuthorRoles {
            role_ids: &ids,
            ..f.roles
        };
        withheld(MeshCheck {
            roles: Some(&[roles]),
            observations: Some(&rows),
            ..f.check()
        });
    }
}
