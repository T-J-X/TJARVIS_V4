// Expected subscriptions derived from the numbered specs and reviewed manifests.
// Keep this fixture independent of the production router. Empty sets are deliberate.
pub const SUBSCRIBERS: &[(&str, &[&str])] = &[
    (
        "server-management-and-automation",
        &["MESSAGE_CREATE", "GUILD_UPDATE"],
    ),
    (
        "tickets-and-transcripts",
        &["INTERACTION_CREATE", "MESSAGE_CREATE"],
    ),
    (
        "onboarding-welcome-and-goodbye",
        &["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"],
    ),
    (
        "moderation-and-auto-mod",
        &["MESSAGE_CREATE", "GUILD_MEMBER_UPDATE"],
    ),
    ("activity-and-audit-logging", &[]),
    ("utilities", &["MESSAGE_CREATE"]),
    (
        "events",
        &[
            "GUILD_SCHEDULED_EVENT_CREATE",
            "GUILD_SCHEDULED_EVENT_UPDATE",
        ],
    ),
    (
        "translations-and-language-mesh",
        &["MESSAGE_CREATE", "MESSAGE_UPDATE", "MESSAGE_DELETE"],
    ),
    (
        "social-alerts",
        &["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"],
    ),
    ("engagement-and-fun", &["MESSAGE_REACTION_ADD"]),
    (
        "bot-personalizer-and-leaderboard",
        &["MESSAGE_CREATE", "GUILD_MEMBER_UPDATE"],
    ),
    (
        "verification-and-anti-raid",
        &["GUILD_MEMBER_ADD", "GUILD_MEMBER_UPDATE"],
    ),
    (
        "auto-responder-and-triggers",
        &["MESSAGE_CREATE", "MESSAGE_UPDATE"],
    ),
    (
        "suggestions-and-community-reports",
        &["MESSAGE_CREATE", "MESSAGE_REACTION_ADD"],
    ),
    (
        "applications-and-staff-recruitment",
        &["INTERACTION_CREATE"],
    ),
    ("booster-perks", &["GUILD_MEMBER_UPDATE", "GUILD_UPDATE"]),
    ("sticky-messages", &["MESSAGE_CREATE"]),
    (
        "confession-and-anonymous-inbox",
        &["MESSAGE_CREATE", "MESSAGE_UPDATE"],
    ),
    (
        "counting-trivia-and-mini-games",
        &["MESSAGE_CREATE", "MESSAGE_REACTION_ADD"],
    ),
    (
        "server-analytics-and-insights",
        &["GUILD_UPDATE", "MESSAGE_CREATE", "GUILD_MEMBER_ADD"],
    ),
    ("voice-features", &["VOICE_STATE_UPDATE"]),
    (
        "invite-tracking-and-rewards",
        &["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"],
    ),
    ("bump-reminders", &[]),
    ("tags-and-canned-responses", &["MESSAGE_CREATE"]),
    (
        "thread-management",
        &["THREAD_CREATE", "THREAD_UPDATE", "THREAD_DELETE"],
    ),
    ("music", &[]),
    (
        "community-goals-and-milestones",
        &["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"],
    ),
    ("trust-and-watchlist-system", &["GUILD_MEMBER_UPDATE"]),
    (
        "member-spotlight-and-server-digest",
        &["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"],
    ),
    ("time-capsule", &["MESSAGE_CREATE"]),
    (
        "role-quiz-and-onboarding-questionnaire",
        &[
            "GUILD_MEMBER_ADD",
            "MESSAGE_REACTION_ADD",
            "INTERACTION_CREATE",
        ],
    ),
    (
        "cross-server-alliance-tools",
        &["GUILD_UPDATE", "MESSAGE_CREATE"],
    ),
    (
        "advanced-economy-and-mini-games",
        &["MESSAGE_REACTION_ADD", "MESSAGE_CREATE"],
    ),
    (
        "collaborative-story",
        &["MESSAGE_CREATE", "MESSAGE_REACTION_ADD"],
    ),
    (
        "dynamic-channel-names",
        &["GUILD_UPDATE", "VOICE_STATE_UPDATE"],
    ),
];

// Adjacent lifecycle events, unsupported labels and job names with no subscribers.
pub const UNROUTED: &[&str] = &[
    "AUDIT_LOG",
    "AUDIT_LOG_ENTRY",
    "AUTO_MODERATION_ACTION_EXECUTION",
    "CHANNEL_DELETE",
    "CHANNEL_PINS_UPDATE",
    "CHANNEL_UPDATE",
    "EVENT_REMINDER",
    "GUILD_AUDIT_LOG_ENTRY_CREATE",
    "GUILD_BAN_ADD",
    "GUILD_BAN_REMOVE",
    "GUILD_CREATE",
    "GUILD_DELETE",
    "GUILD_MEMBERS_CHUNK",
    "GUILD_ROLE_DELETE",
    "GUILD_ROLE_UPDATE",
    "GUILD_SCHEDULED_EVENT_DELETE",
    "GUILD_SCHEDULED_EVENT_USER_ADD",
    "GUILD_SCHEDULED_EVENT_USER_REMOVE",
    "GUILD_VOICE_STATE_UPDATE",
    "INVITE_CREATE",
    "INVITE_DELETE",
    "MESSAGE_DELETE_BULK",
    "MESSAGE_POLL_VOTE_ADD",
    "MESSAGE_POLL_VOTE_REMOVE",
    "MESSAGE_REACTION_REMOVE",
    "MESSAGE_REACTION_REMOVE_ALL",
    "PRESENCE_UPDATE",
    "RSS_ITEM_CREATED",
    "THREAD_LIST_SYNC",
    "THREAD_MEMBERS_UPDATE",
    "TIMER_TICK",
    "VOICE_SERVER_UPDATE",
    "WEBHOOKS_UPDATE",
];

// Declared in the registry, but not a launch subscription on the gateway.
pub const DECLARED_ONLY: &[(&str, &str)] = &[
    ("activity-and-audit-logging", "AUDIT_LOG_ENTRY"),
    ("activity-and-audit-logging", "AUDIT_LOG"),
    ("voice-features", "GUILD_VOICE_STATE_UPDATE"),
    ("bump-reminders", "TIMER_TICK"),
    ("music", "VOICE_STATE_UPDATE"),
    ("trust-and-watchlist-system", "AUDIT_LOG_ENTRY"),
    ("time-capsule", "TIMER_TICK"),
];
