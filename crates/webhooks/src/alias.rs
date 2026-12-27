use std::collections::BTreeSet;
use std::fmt;

pub const ALL_SCOPE_MARKER: &str = "*";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WebhookAliasId(String);

#[derive(Clone, PartialEq, Eq)]
pub struct SecretRef(String);

#[derive(Clone, PartialEq, Eq)]
pub struct WebhookTokenRef(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookAlias {
    pub id: WebhookAliasId,
    pub guild_id: String,
    pub alias_name: String,
    pub provider_ref_id: String,
    pub target_channel_id: String,
    pub scope: WebhookAliasScope,
    pub enabled: bool,
    pub secret_ref: Option<SecretRef>,
    pub token_ref: Option<WebhookTokenRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookAliasPublic {
    pub id: WebhookAliasId,
    pub guild_id: String,
    pub alias_name: String,
    pub provider_ref_id: String,
    pub target_channel_id: String,
    pub scope: WebhookAliasScope,
    pub enabled: bool,
    pub has_secret_ref: bool,
    pub has_token_ref: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookAliasScopeProjection {
    pub module_ids: Vec<String>,
    pub channel_ids: Vec<String>,
    pub is_global: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WebhookAliasScope {
    pub module_scope: BTreeSet<String>,
    pub channel_scope: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasScopeFilter {
    pub module_id: Option<String>,
    pub channel_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookAliasScopeRule {
    pub allowed: WebhookAliasScope,
}

impl WebhookAliasId {
    pub fn new<T>(value: T) -> Self
    where
        T: Into<String>,
    {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WebhookAliasId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl SecretRef {
    pub fn new<T>(value: T) -> Self
    where
        T: Into<String>,
    {
        Self(value.into())
    }

    pub fn is_present(&self) -> bool {
        !self.0.is_empty()
    }
}

impl fmt::Debug for SecretRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_present() {
            f.write_str("SecretRef([redacted])")
        } else {
            f.write_str("SecretRef(empty)")
        }
    }
}

impl fmt::Display for SecretRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_present() {
            f.write_str("[redacted]")
        } else {
            f.write_str("")
        }
    }
}

impl WebhookTokenRef {
    pub fn new<T>(value: T) -> Self
    where
        T: Into<String>,
    {
        Self(value.into())
    }

    pub fn is_present(&self) -> bool {
        !self.0.is_empty()
    }
}

impl fmt::Debug for WebhookTokenRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_present() {
            f.write_str("WebhookTokenRef([redacted])")
        } else {
            f.write_str("WebhookTokenRef(empty)")
        }
    }
}

impl fmt::Display for WebhookTokenRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_present() {
            f.write_str("[redacted]")
        } else {
            f.write_str("")
        }
    }
}

impl AliasScopeFilter {
    pub fn new(
        module_id: Option<impl Into<String>>,
        channel_id: Option<impl Into<String>>,
    ) -> Self {
        Self {
            module_id: module_id.map(Into::into),
            channel_id: channel_id.map(Into::into),
        }
    }

    pub fn for_module<T: Into<String>>(module_id: T) -> Self {
        Self {
            module_id: Some(module_id.into()),
            channel_id: None,
        }
    }

    pub fn for_channel<T: Into<String>>(channel_id: T) -> Self {
        Self {
            module_id: None,
            channel_id: Some(channel_id.into()),
        }
    }

    pub fn for_module_and_channel<T: Into<String>>(module_id: T, channel_id: T) -> Self {
        Self {
            module_id: Some(module_id.into()),
            channel_id: Some(channel_id.into()),
        }
    }
}

impl WebhookAliasScope {
    pub fn global() -> Self {
        Self::default()
    }

    pub fn with_module<T: Into<String>>(module_id: T) -> Self {
        let mut scope = Self::default();
        scope.module_scope.insert(module_id.into());
        scope
    }

    pub fn with_channel<T: Into<String>>(channel_id: T) -> Self {
        let mut scope = Self::default();
        scope.channel_scope.insert(channel_id.into());
        scope
    }

    pub fn with_module_and_channel<T: Into<String>>(module_id: T, channel_id: T) -> Self {
        let mut scope = Self::default();
        scope.module_scope.insert(module_id.into());
        scope.channel_scope.insert(channel_id.into());
        scope
    }

    pub fn allows_all_module(&self) -> bool {
        self.module_scope.is_empty()
    }

    pub fn allows_all_channels(&self) -> bool {
        self.channel_scope.is_empty()
    }

    pub fn matches_filter(&self, filter: &AliasScopeFilter) -> bool {
        let module_matches = match filter.module_id.as_ref() {
            None => true,
            Some(module_id) => {
                self.module_scope.is_empty() || self.module_scope.contains(module_id)
            }
        };

        let channel_matches = match filter.channel_id.as_ref() {
            None => true,
            Some(channel_id) => {
                self.channel_scope.is_empty() || self.channel_scope.contains(channel_id)
            }
        };

        module_matches && channel_matches
    }

    pub fn to_projection(&self) -> WebhookAliasScopeProjection {
        WebhookAliasScopeProjection {
            module_ids: self.module_scope.iter().cloned().collect(),
            channel_ids: self.channel_scope.iter().cloned().collect(),
            is_global: self.module_scope.is_empty() && self.channel_scope.is_empty(),
        }
    }

    pub fn as_rule(module_ids: Vec<String>, channel_ids: Vec<String>) -> Self {
        let mut scope = Self::default();
        scope.module_scope.extend(module_ids);
        scope.channel_scope.extend(channel_ids);
        scope
    }
}

impl WebhookAlias {
    pub fn new<T: Into<String>>(
        id: WebhookAliasId,
        guild_id: T,
        alias_name: T,
        provider_ref_id: T,
        target_channel_id: T,
        scope: WebhookAliasScope,
        enabled: bool,
    ) -> Self {
        Self {
            id,
            guild_id: guild_id.into(),
            alias_name: alias_name.into(),
            provider_ref_id: provider_ref_id.into(),
            target_channel_id: target_channel_id.into(),
            scope,
            enabled,
            secret_ref: None,
            token_ref: None,
        }
    }

    pub fn with_secret_ref(mut self, secret_ref: SecretRef) -> Self {
        self.secret_ref = Some(secret_ref);
        self
    }

    pub fn with_token_ref(mut self, token_ref: WebhookTokenRef) -> Self {
        self.token_ref = Some(token_ref);
        self
    }

    pub fn to_public(&self) -> WebhookAliasPublic {
        WebhookAliasPublic {
            id: self.id.clone(),
            guild_id: self.guild_id.clone(),
            alias_name: self.alias_name.clone(),
            provider_ref_id: self.provider_ref_id.clone(),
            target_channel_id: self.target_channel_id.clone(),
            scope: self.scope.clone(),
            enabled: self.enabled,
            has_secret_ref: self.secret_ref.as_ref().is_some_and(SecretRef::is_present),
            has_token_ref: self
                .token_ref
                .as_ref()
                .is_some_and(WebhookTokenRef::is_present),
        }
    }

    /// Partial discovery filter. This does not bind a guild, alias or destination.
    pub fn matches_filter(&self, filter: &AliasScopeFilter) -> bool {
        self.scope.matches_filter(filter) && self.enabled
    }

    /// Check a concrete request against this enabled alias and both allowlists.
    /// Use a fully resolved scope. Missing scope data must not default to global.
    /// A match does not verify permissions, entitlements or delivery readiness.
    #[must_use]
    pub fn matches_delivery_scope(
        &self,
        guild_id: &str,
        alias_id: &str,
        module_id: &str,
        target_channel_id: &str,
    ) -> bool {
        fn concrete(id: &str) -> bool {
            !id.is_empty()
                && id != ALL_SCOPE_MARKER
                && id.trim() == id
                && !id.chars().any(char::is_control)
        }

        self.enabled
            && self.guild_id == guild_id
            && self.id.as_str() == alias_id
            && self.target_channel_id == target_channel_id
            && [guild_id, alias_id, module_id, target_channel_id]
                .into_iter()
                .all(concrete)
            && (self.scope.allows_all_module() || self.scope.module_scope.contains(module_id))
            && (self.scope.allows_all_channels()
                || self.scope.channel_scope.contains(target_channel_id))
            // Never silently discard a malformed restriction from a mixed list.
            && self.scope.module_scope.iter().chain(&self.scope.channel_scope).all(|id| concrete(id))
    }

    pub fn scope_projection(&self) -> WebhookAliasScopeProjection {
        self.scope.to_projection()
    }
}

impl WebhookAliasScopeRule {
    pub fn any() -> Self {
        Self {
            allowed: WebhookAliasScope::global(),
        }
    }

    pub fn for_module<T: Into<String>>(module_id: T) -> Self {
        Self {
            allowed: WebhookAliasScope::with_module(module_id),
        }
    }

    pub fn for_channel<T: Into<String>>(channel_id: T) -> Self {
        Self {
            allowed: WebhookAliasScope::with_channel(channel_id),
        }
    }

    pub fn for_module_and_channel<T: Into<String>>(module_id: T, channel_id: T) -> Self {
        Self {
            allowed: WebhookAliasScope::with_module_and_channel(module_id, channel_id),
        }
    }

    /// Optional discovery dimensions cannot authorize a concrete delivery.
    pub fn is_match(&self, module_id: Option<&str>, channel_id: Option<&str>) -> bool {
        let filter = AliasScopeFilter {
            module_id: module_id.map(ToString::to_string),
            channel_id: channel_id.map(ToString::to_string),
        };
        self.allowed.matches_filter(&filter)
    }
}
