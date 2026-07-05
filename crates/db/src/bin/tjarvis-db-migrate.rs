use std::{env, fs, path::Path};

use sha2::{Digest, Sha256};
use tjarvis_db::migration_file_names;
use tokio_postgres::NoTls;

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("migration failed: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let database_url = env::var("DATABASE_URL").map_err(|_| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "DATABASE_URL is required")
    })?;

    let (mut client, connection) = tokio_postgres::connect(&database_url, NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("database connection error: {e}");
        }
    });

    ensure_migration_table(&client).await?;

    let migrations_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");

    let mut skipped = 0usize;
    let mut applied = 0usize;

    for filename in migration_file_names() {
        match apply_migration_file(&mut client, &migrations_dir, filename).await {
            Ok(MigrationResult::Skipped) => {
                println!("{filename}: skip");
                skipped += 1;
            }
            Ok(MigrationResult::Applied) => {
                println!("{filename}: applied");
                applied += 1;
            }
            Err(err) => {
                return Err(format!("{filename}: {err}").into());
            }
        }
    }

    println!("migration run summary: applied={applied}, skipped={skipped}");
    Ok(())
}

enum MigrationResult {
    Skipped,
    Applied,
}

async fn apply_migration_file(
    client: &mut tokio_postgres::Client,
    migrations_dir: &Path,
    filename: &str,
) -> Result<MigrationResult, Box<dyn std::error::Error + Send + Sync>> {
    let migration_path = migrations_dir.join(filename);
    let sql = fs::read_to_string(&migration_path)?;
    let checksum = compute_checksum(&sql);

    let existing_checksum: Option<String> = client
        .query_opt(
            "SELECT checksum FROM tjarvis_schema_migrations WHERE filename = $1",
            &[&filename],
        )
        .await?
        .map(|row| row.get::<_, String>(0));

    match existing_checksum {
        Some(stored) if stored == checksum => Ok(MigrationResult::Skipped),
        Some(_) => Err(format!("checksum mismatch (recorded checksum differs)").into()),
        None => {
            let tx = client.transaction().await?;
            tx.batch_execute(&sql).await?;
            tx.execute(
                "INSERT INTO tjarvis_schema_migrations (filename, checksum) VALUES ($1, $2)",
                &[&filename, &checksum],
            )
            .await?;
            tx.commit().await?;
            Ok(MigrationResult::Applied)
        }
    }
}

fn compute_checksum(sql: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sql.as_bytes());
    hex::encode(hasher.finalize())
}

async fn ensure_migration_table(
    client: &tokio_postgres::Client,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    client
        .execute(
            "CREATE TABLE IF NOT EXISTS tjarvis_schema_migrations (\
                filename TEXT PRIMARY KEY,\
                checksum TEXT NOT NULL,\
                applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()\
            )",
            &[],
        )
        .await?;
    Ok(())
}
