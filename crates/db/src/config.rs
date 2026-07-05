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
    let trimmed = database_url.trim();
    let Some((scheme, remainder)) = trimmed.split_once("://") else {
        return "<redacted-database-url>".to_string();
    };

    if let Some((_credentials, host_part)) = remainder.split_once('@') {
        return format!("{scheme}://***@{host_part}");
    }

    format!("{scheme}://{remainder}")
}
