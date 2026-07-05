pub const PACKAGE_NAME: &str = "auth";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PermissionLevel {
    View,
    Edit,
    Publish,
    Admin,
}

impl PermissionLevel {
    pub const fn as_str(&self) -> &'static str {
        match self {
            PermissionLevel::View => "View",
            PermissionLevel::Edit => "Edit",
            PermissionLevel::Publish => "Publish",
            PermissionLevel::Admin => "Admin",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthoritySource {
    Owner,
    DiscordAdministrator,
    ManageGuild,
    Manual,
    Tjarvis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PermissionScope {
    Guild,
    Module(String),
}

impl PermissionScope {
    pub fn module_id(&self) -> Option<&str> {
        match self {
            PermissionScope::Module(module_id) => Some(module_id.as_str()),
            PermissionScope::Guild => None,
        }
    }

    pub fn matches(&self, request: &PermissionScope) -> bool {
        match (self, request) {
            (PermissionScope::Guild, PermissionScope::Guild) => true,
            (PermissionScope::Module(a), PermissionScope::Module(b)) => a == b,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionGrant {
    pub source: AuthoritySource,
    pub scope: PermissionScope,
    pub level: PermissionLevel,
    pub granted_to: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionDecisionContext {
    pub authorities: Vec<AuthoritySource>,
    pub manual_grants: Vec<PermissionGrant>,
    pub tjarvis_grants: Vec<PermissionGrant>,
    pub hard_denials: Vec<PermissionScope>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionDecisionRequest {
    pub scope: PermissionScope,
    pub requested_level: PermissionLevel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionDecisionReason {
    pub code: &'static str,
    pub message: &'static str,
    pub soft_warning: bool,
    pub hard_denial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionDecision {
    pub request: PermissionDecisionRequest,
    pub granted: bool,
    pub effective_level: Option<PermissionLevel>,
    pub hard_denied: bool,
    pub soft_warning: bool,
    pub reasons: Vec<PermissionDecisionReason>,
}

impl PermissionDecisionContext {
    fn has_admin_authority(&self) -> bool {
        self.authorities.iter().any(|authority| {
            matches!(
                authority,
                AuthoritySource::Owner | AuthoritySource::DiscordAdministrator
            )
        })
    }

    fn has_manage_guild_only(&self) -> bool {
        self.authorities
            .iter()
            .any(|authority| matches!(authority, AuthoritySource::ManageGuild))
    }

    fn collect_scoped_grants(&self, scope: &PermissionScope) -> Vec<PermissionLevel> {
        let mut module_levels = self
            .manual_grants
            .iter()
            .filter(|grant| grant.scope.matches(scope))
            .map(|grant| grant.level)
            .collect::<Vec<_>>();
        let mut tjarvis_levels = self
            .tjarvis_grants
            .iter()
            .filter(|grant| grant.scope.matches(scope))
            .map(|grant| grant.level)
            .collect::<Vec<_>>();

        module_levels.append(&mut tjarvis_levels);
        module_levels
    }
}

pub fn evaluate_permission(
    context: &PermissionDecisionContext,
    request: PermissionDecisionRequest,
) -> PermissionDecision {
    if context
        .hard_denials
        .iter()
        .any(|denial_scope| denial_scope.matches(&request.scope))
    {
        return PermissionDecision {
            request,
            granted: false,
            effective_level: None,
            hard_denied: true,
            soft_warning: false,
            reasons: vec![PermissionDecisionReason {
                code: "hard_deny_scope",
                message: "Hard deny configured for this scope in RBAC interface model.",
                soft_warning: false,
                hard_denial: true,
            }],
        };
    }

    if context.has_admin_authority() {
        return PermissionDecision {
            request,
            granted: true,
            effective_level: Some(PermissionLevel::Admin),
            hard_denied: false,
            soft_warning: false,
            reasons: vec![PermissionDecisionReason {
                code: "owner_or_discord_admin",
                message: "Owner and Discord Administrator map to Admin authority in scaffold.",
                soft_warning: false,
                hard_denial: false,
            }],
        };
    }

    let mut reasons: Vec<PermissionDecisionReason> = Vec::new();

    if context.has_manage_guild_only() {
        reasons.push(PermissionDecisionReason {
            code: "manage_guild_not_dashboard",
            message:
                "MANAGE_GUILD is tracked, but it does not grant dashboard access in this interface slice.",
            soft_warning: true,
            hard_denial: false,
        });
    }

    let effective_level = context
        .collect_scoped_grants(&request.scope)
        .into_iter()
        .max();
    let has_soft_warning = reasons.iter().any(|reason| reason.soft_warning);

    match effective_level {
        Some(level) if level >= request.requested_level => PermissionDecision {
            request,
            granted: true,
            effective_level: Some(level),
            hard_denied: false,
            soft_warning: has_soft_warning,
            reasons,
        },
        Some(level) => {
            reasons.push(PermissionDecisionReason {
                code: "insufficient_level",
                message:
                    "A scoped grant exists, but the level is below requested operation threshold.",
                soft_warning: true,
                hard_denial: false,
            });
            PermissionDecision {
                request,
                granted: false,
                effective_level: Some(level),
                hard_denied: false,
                soft_warning: true,
                reasons,
            }
        }
        None => PermissionDecision {
            request,
            effective_level: None,
            hard_denied: false,
            soft_warning: has_soft_warning,
            granted: false,
            reasons,
        },
    }
}
