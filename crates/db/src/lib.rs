pub const PACKAGE_NAME: &str = "db";

pub mod migrations;
pub use migrations::migration_file_names;
pub use migrations::MIGRATIONS;
