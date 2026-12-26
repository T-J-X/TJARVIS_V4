use std::env;
use std::fmt;

#[derive(Clone)]
pub struct DbConfig {
    database_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbConfigError {
    MissingDatabaseUrl,
    InvalidDatabaseUrl,
}

impl fmt::Display for DbConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingDatabaseUrl => {
                write!(f, "missing DATABASE_URL environment variable")
            }
            Self::InvalidDatabaseUrl => {
                write!(f, "DATABASE_URL must contain a non-empty value")
            }
        }
    }
}

impl std::error::Error for DbConfigError {}

impl DbConfig {
    pub fn from_env() -> Result<Self, DbConfigError> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| DbConfigError::MissingDatabaseUrl)?;
        let database_url = database_url.trim();
        if database_url.is_empty() {
            return Err(DbConfigError::InvalidDatabaseUrl);
        }

        Ok(Self {
            database_url: database_url.to_string(),
        })
    }

    pub fn from_url(database_url: impl Into<String>) -> Self {
        Self {
            database_url: database_url.into(),
        }
    }

    pub(crate) fn database_url(&self) -> &str {
        &self.database_url
    }

    pub fn redacted_url(&self) -> String {
        redact_database_url(&self.database_url)
    }
}

impl fmt::Debug for DbConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DbConfig")
            .field("database_url", &self.redacted_url())
            .finish()
    }
}

fn redact_database_url(database_url: &str) -> String {
    const REDACTED: &str = "<redacted-database-url>";
    let Some((scheme, address)) = database_url.trim().split_once("://") else {
        return REDACTED.to_owned();
    };

    // Only show simple endpoints. Options can contain credentials and an
    // ambiguous authority cannot be safely redacted by splitting at '@'.
    if !matches!(scheme, "postgres" | "postgresql")
        || address.is_empty()
        || address.contains(['?', '#'])
        || address.chars().any(|c| c.is_whitespace() || c.is_control())
        || address.matches('@').count() > 1
    {
        return REDACTED.to_owned();
    }

    let (mask, endpoint) = match address.split_once('@') {
        Some((_, endpoint)) => ("***@", endpoint),
        None => ("", address),
    };
    let (authority, database) = endpoint.split_once('/').unwrap_or((endpoint, ""));
    let simple_name = |value: &str| {
        value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    };
    // Display a single simple host or bracketed IPv6 address and, when
    // present, a numeric port. Anything more complex stays fully opaque.
    let valid_host = if authority.starts_with('[') {
        authority.parse::<std::net::SocketAddrV6>().is_ok()
            || authority
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .is_some_and(|ip| ip.parse::<std::net::Ipv6Addr>().is_ok())
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        !host.is_empty()
            && simple_name(host)
            && port.is_none_or(|port| {
                port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok()
            })
    };
    if !valid_host || !simple_name(database) {
        return REDACTED.to_owned();
    }
    format!("{scheme}://{mask}{endpoint}")
}
