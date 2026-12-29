//! Proposed paid guild pages. Only synthetic inputs enter this acceptance model.
#[path = "fixtures/guild_landing.rs"]
mod page;
use page::*;
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_auth::{
    AuthoritySource, PermissionDecisionContext, PermissionGrant, PermissionLevel, PermissionScope,
};

const A: Scope<'static> = Scope {
    guild: "private-guild-a",
    at: UNIX_EPOCH,
};
const B: Scope<'static> = Scope {
    guild: "private-guild-b",
    ..A
};
const ACTOR: &str = "private-editor";
const PAID: PageAccess<'static> = PageAccess {
    scope: A,
    enabled: true,
    paid_page_entitled: true,
};
const LOGO: Image<'static> = Image {
    slot: Slot::Logo,
    key: "private-logo-key",
    version: 1,
    alt: "A telescope",
};
const BANNER: Image<'static> = Image {
    slot: Slot::Banner,
    key: "private-banner-key",
    version: 3,
    alt: "An observatory at night",
};
const LOGO_CHECK: MediaCheck<'static> = MediaCheck {
    scope: A,
    image: LOGO,
    owned: true,
    approved_for_public_use: true,
};
const BANNER_CHECK: MediaCheck<'static> = MediaCheck {
    image: BANNER,
    ..LOGO_CHECK
};
const DRAFT: Draft<'static> = Draft {
    guild: A.guild,
    revision: 12,
    name: "Night Sky Club",
    welcome: "Welcome to our weekly stargazing group.",
    text: [22, 34, 54],
    background: [251, 251, 251],
    steps: &[
        (
            Step::Welcome,
            "Read the observing guide before your first meetup.",
        ),
        (
            Step::Verify,
            "Complete verification inside the server. Never share a code.",
        ),
        (Step::Roles, "Choose observing alerts in the roles channel."),
    ],
    images: &[LOGO, BANNER],
    links: &[Step::Welcome, Step::Verify, Step::Roles],
};
const READ: Review<'static> = Review {
    scope: A,
    draft: DRAFT,
    media: &[LOGO_CHECK, BANNER_CHECK],
    links_approved: true,
};

fn owner() -> PermissionDecisionContext {
    PermissionDecisionContext {
        authorities: vec![AuthoritySource::Owner],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    }
}

fn admin(permissions: &PermissionDecisionContext, operation: Operation) -> Admin<'_> {
    Admin {
        scope: A,
        authenticated_actor: ACTOR,
        permissions,
        operation,
        page_operation_allowed: true,
    }
}

fn view<'a>(read: Review<'a>) -> Option<Preview<'a>> {
    preview(
        A,
        ACTOR,
        &[PAID],
        &[admin(&owner(), Operation::Preview)],
        |scope| {
            assert!(scope == A);
            Some(read)
        },
    )
}

fn approved() -> Confirmed<'static> {
    view(READ)
        .unwrap()
        .confirm(
            true,
            A,
            ACTOR,
            &[PAID],
            &[admin(&owner(), Operation::Confirm)],
            |_| Some(READ),
        )
        .unwrap()
}

#[test]
fn approved_copy_matches_preview_and_exposes_only_the_chosen_content() {
    let pinned = approved();
    let live = Published {
        scope: A,
        confirmation: &pinned,
    };
    let page = public_html(A, &[PAID], &[live], |_| Some(READ)).unwrap();
    assert_eq!(page, view(READ).unwrap().html());
    for text in [
        DRAFT.name,
        DRAFT.welcome,
        LOGO.alt,
        BANNER.alt,
        "rgb(22,34,54)",
        "rgb(251,251,251)",
    ] {
        assert!(page.contains(text));
    }
    for (_, copy) in DRAFT.steps {
        assert!(page.contains(copy));
    }
    let mut last = 0;
    for prefix in [
        r##"<a href="#start">"##,
        r##"<a href="#verify">"##,
        r##"<a href="#roles">"##,
        r#"<h2 id="start" tabindex="-1">Get started</h2>"#,
        r#"<h2 id="verify" tabindex="-1">Verify membership</h2>"#,
        r#"<h2 id="roles" tabindex="-1">Choose your roles</h2>"#,
    ] {
        let index = page
            .find(prefix)
            .expect("missing navigation target or heading");
        assert!(last < index);
        last = index;
    }
    for private in [
        A.guild, B.guild, ACTOR, LOGO.key, BANNER.key, "src=", "<form", "<script", "https:",
    ] {
        assert!(!page.contains(private));
    }
    assert_eq!(page.matches("<a href=\"#").count(), 3);
    // A reproducible, synthetic document for the isolated browser check.
    println!("{page}");
}

#[test]
fn a_draft_has_no_implicit_links_media_steps_or_publication() {
    let simple = Review {
        draft: Draft {
            images: &[],
            steps: &[],
            links: &[],
            ..DRAFT
        },
        media: &[],
        links_approved: false,
        ..READ
    };
    let draft = view(simple).unwrap();
    for absent in ["<nav", "<a ", "<h2", "<bdi"] {
        assert!(!draft.html().contains(absent));
    }
    assert!(public_html(A, &[PAID], &[], |_| panic!("unpublished")).is_none());
    assert!(draft
        .confirm(
            false,
            A,
            ACTOR,
            &[PAID],
            &[admin(&owner(), Operation::Confirm)],
            |_| panic!("no confirmation")
        )
        .is_none());
}

#[test]
fn admin_and_paid_eligibility_are_independent_before_any_draft_read() {
    let context = owner();
    let valid = admin(&context, Operation::Preview);
    let stale = Scope {
        at: UNIX_EPOCH + Duration::from_secs(1),
        ..A
    };
    for grants in [
        &[][..],
        &[PAID, PAID],
        &[PageAccess {
            enabled: false,
            ..PAID
        }],
        &[PageAccess {
            paid_page_entitled: false,
            ..PAID
        }],
        &[PageAccess { scope: B, ..PAID }],
        &[PageAccess {
            scope: stale,
            ..PAID
        }],
    ] {
        assert!(preview(A, ACTOR, grants, &[valid], |_| panic!("private")).is_none());
    }
    for admins in [
        &[][..],
        &[valid, valid],
        &[Admin {
            authenticated_actor: "other",
            ..valid
        }],
        &[Admin { scope: B, ..valid }],
        &[Admin {
            scope: stale,
            ..valid
        }],
        &[Admin {
            page_operation_allowed: false,
            ..valid
        }],
        &[Admin {
            operation: Operation::Confirm,
            ..valid
        }],
    ] {
        assert!(preview(A, ACTOR, &[PAID], admins, |_| panic!("private")).is_none());
    }
    let delegated = PermissionGrant {
        scope: PermissionScope::Guild,
        level: PermissionLevel::Publish,
        source: AuthoritySource::Manual,
        granted_to: ACTOR.into(),
    };
    for permissions in [
        PermissionDecisionContext {
            authorities: vec![AuthoritySource::ManageGuild],
            ..owner()
        },
        PermissionDecisionContext {
            hard_denials: vec![PermissionScope::Guild],
            ..owner()
        },
        PermissionDecisionContext {
            authorities: vec![],
            manual_grants: vec![delegated.clone()],
            ..owner()
        },
        PermissionDecisionContext {
            authorities: vec![],
            manual_grants: vec![PermissionGrant {
                level: PermissionLevel::Admin,
                granted_to: "other".into(),
                ..delegated
            }],
            ..owner()
        },
    ] {
        assert!(preview(
            A,
            ACTOR,
            &[PAID],
            &[admin(&permissions, Operation::Preview)],
            |_| panic!("unauthorized")
        )
        .is_none());
    }
    let discord = PermissionDecisionContext {
        authorities: vec![AuthoritySource::DiscordAdministrator],
        ..owner()
    };
    assert!(preview(
        A,
        ACTOR,
        &[PAID],
        &[admin(&discord, Operation::Preview)],
        |_| Some(READ)
    )
    .is_some());
}

#[test]
fn no_partial_copy_on_mixed_ownership_changed_assets_or_unapproved_navigation() {
    for bad in [
        MediaCheck {
            scope: B,
            ..LOGO_CHECK
        },
        MediaCheck {
            owned: false,
            ..LOGO_CHECK
        },
        MediaCheck {
            approved_for_public_use: false,
            ..LOGO_CHECK
        },
        MediaCheck {
            image: Image { version: 2, ..LOGO },
            ..LOGO_CHECK
        },
        MediaCheck {
            image: Image {
                alt: "Changed",
                ..LOGO
            },
            ..LOGO_CHECK
        },
        BANNER_CHECK,
    ] {
        assert!(view(Review {
            media: &[bad, BANNER_CHECK],
            ..READ
        })
        .is_none());
    }
    assert!(view(Review {
        media: &[LOGO_CHECK],
        ..READ
    })
    .is_none());
    assert!(view(Review {
        links_approved: false,
        ..READ
    })
    .is_none());
    for draft in [
        Draft {
            guild: B.guild,
            ..DRAFT
        },
        Draft {
            images: &[LOGO, LOGO],
            ..DRAFT
        },
        Draft {
            steps: &[(Step::Roles, "Only roles")],
            ..DRAFT
        },
        Draft {
            steps: &[(Step::Verify, "One"), (Step::Verify, "Two")],
            links: &[],
            ..DRAFT
        },
        Draft {
            links: &[Step::Roles, Step::Roles],
            ..DRAFT
        },
        Draft {
            revision: 0,
            ..DRAFT
        },
        Draft {
            name: "   ",
            ..DRAFT
        },
        Draft {
            welcome: "Text\u{202e} hidden",
            ..DRAFT
        },
        Draft {
            text: [118; 3],
            background: [253; 3],
            ..DRAFT
        },
    ] {
        assert!(view(Review { draft, ..READ }).is_none());
    }
    assert!(view(Review { scope: B, ..READ }).is_none());
    // The contrast ratios at 253 and 254 straddle 4.5 to 1.
    assert!(view(Review {
        draft: Draft {
            text: [118; 3],
            background: [254; 3],
            ..DRAFT
        },
        ..READ
    })
    .is_some());
}

#[test]
fn plain_copy_is_escaped_and_never_creates_a_new_link_or_control() {
    let draft = Draft {
        name: "Talk <&> \"listen\"",
        welcome: "</p><script>bad()</script>",
        steps: &[(Step::Verify, "<a href='example'>Here</a>")],
        links: &[],
        ..DRAFT
    };
    let preview = view(Review { draft, ..READ }).unwrap();
    let html = preview.html();
    assert!(html.contains("Talk &lt;&amp;&gt; &quot;listen&quot;"));
    assert!(html.contains("&lt;/p&gt;&lt;script&gt;bad()&lt;/script&gt;"));
    assert!(html.contains("href=&#39;example&#39;"));
    assert!(!html.contains("<a ") && !html.contains("<script"));
}

#[test]
fn confirming_requires_fresh_permissions_and_the_identical_reviewed_draft() {
    let owner = owner();
    let publish = admin(&owner, Operation::Confirm);
    let attempt = || view(READ).unwrap();
    assert!(attempt()
        .confirm(
            true,
            A,
            ACTOR,
            &[PAID],
            &[admin(&owner, Operation::Preview)],
            |_| panic!("wrong action")
        )
        .is_none());
    assert!(attempt()
        .confirm(true, A, "other", &[PAID], &[publish], |_| panic!(
            "wrong actor"
        ))
        .is_none());
    assert!(attempt()
        .confirm(true, B, ACTOR, &[PAID], &[publish], |_| panic!(
            "wrong guild"
        ))
        .is_none());
    assert!(attempt()
        .confirm(true, A, ACTOR, &[], &[publish], |_| panic!(
            "paid access withdrawn"
        ))
        .is_none());
    assert!(attempt()
        .confirm(true, A, ACTOR, &[PAID], &[], |_| panic!("admin withdrawn"))
        .is_none());
    for read in [
        None,
        Some(Review {
            draft: Draft {
                revision: 13,
                ..DRAFT
            },
            ..READ
        }),
        Some(Review {
            draft: Draft {
                welcome: "A different welcome",
                ..DRAFT
            },
            ..READ
        }),
        Some(Review {
            links_approved: false,
            ..READ
        }),
    ] {
        assert!(attempt()
            .confirm(true, A, ACTOR, &[PAID], &[publish], |_| read)
            .is_none());
    }
    let later = Scope {
        at: A.at + Duration::from_secs(1),
        ..A
    };
    let next = || {
        attempt().confirm(
            true,
            later,
            ACTOR,
            &[PageAccess {
                scope: later,
                ..PAID
            }],
            &[Admin {
                scope: later,
                ..publish
            }],
            |_| Some(READ),
        )
    };
    assert!(
        next().is_none(),
        "a current decision cannot rescue stale draft evidence"
    );
}

#[test]
fn live_evidence_is_bound_to_the_published_revision_guild_and_instant() {
    let confirmed = approved();
    let active = || Published {
        scope: A,
        confirmation: &confirmed,
    };
    let revoked = PageAccess {
        paid_page_entitled: false,
        ..PAID
    };
    assert!(public_html(A, &[revoked], &[active()], |_| panic!("revoked")).is_none());
    assert!(public_html(A, &[PAID], &[active(), active()], |_| panic!("ambiguous")).is_none());
    assert!(public_html(
        B,
        &[PageAccess { scope: B, ..PAID }],
        &[Published {
            scope: B,
            ..active()
        }],
        |_| panic!("cross-guild")
    )
    .is_none());
    let later = Scope {
        at: A.at + Duration::from_secs(1),
        ..A
    };
    assert!(public_html(
        later,
        &[PageAccess {
            scope: later,
            ..PAID
        }],
        &[active()],
        |_| panic!("stale")
    )
    .is_none());
    for read in [
        None,
        Some(Review { scope: B, ..READ }),
        Some(Review {
            links_approved: false,
            ..READ
        }),
        Some(Review {
            draft: Draft {
                revision: 13,
                ..DRAFT
            },
            ..READ
        }),
        Some(Review {
            draft: Draft {
                name: "Unreviewed",
                ..DRAFT
            },
            ..READ
        }),
    ] {
        assert!(public_html(A, &[PAID], &[active()], |_| read).is_none());
    }
}

#[test]
fn repeated_reads_require_fresh_media_and_non_decreasing_instants() {
    let later = Scope {
        at: A.at + Duration::from_secs(1),
        ..A
    };
    let refreshed = [
        MediaCheck {
            scope: later,
            ..LOGO_CHECK
        },
        MediaCheck {
            scope: later,
            ..BANNER_CHECK
        },
    ];
    let fresh = Review {
        scope: later,
        media: &refreshed,
        ..READ
    };
    let grant = PageAccess {
        scope: later,
        ..PAID
    };
    let owner = owner();
    let admin_at = |operation| Admin {
        scope: later,
        ..admin(&owner, operation)
    };
    let draft = preview(
        later,
        ACTOR,
        &[grant],
        &[admin_at(Operation::Preview)],
        |_| Some(fresh),
    )
    .unwrap();
    assert!(draft
        .confirm(
            true,
            A,
            ACTOR,
            &[PAID],
            &[admin(&owner, Operation::Confirm)],
            |_| panic!("backward")
        )
        .is_none());
    let confirm = |read| {
        view(READ).unwrap().confirm(
            true,
            later,
            ACTOR,
            &[grant],
            &[admin_at(Operation::Confirm)],
            |_| Some(read),
        )
    };
    assert!(
        confirm(Review {
            scope: later,
            ..READ
        })
        .is_none(),
        "stale media"
    );
    let pinned = confirm(fresh).unwrap();
    let live = |scope| Published {
        scope,
        confirmation: &pinned,
    };
    assert!(public_html(A, &[PAID], &[live(A)], |_| panic!("backward")).is_none());
    assert_eq!(
        public_html(later, &[grant], &[live(later)], |_| Some(fresh)).unwrap(),
        view(READ).unwrap().html()
    );
}

#[test]
fn invisible_only_labels_are_not_descriptions_and_joiners_inside_text_survive() {
    for value in ["\u{200b}", "\u{feff}", " \u{200d}\u{fe0f} "] {
        assert!(view(Review {
            draft: Draft {
                name: value,
                ..DRAFT
            },
            ..READ
        })
        .is_none());
        let image = Image { alt: value, ..LOGO };
        assert!(view(Review {
            draft: Draft {
                images: &[image],
                ..DRAFT
            },
            media: &[MediaCheck {
                image,
                ..LOGO_CHECK
            }],
            ..READ
        })
        .is_none());
    }
    let name = "星空 👩\u{200d}🚀";
    assert!(view(Review {
        draft: Draft { name, ..DRAFT },
        ..READ
    })
    .unwrap()
    .html()
    .contains(name));
}
