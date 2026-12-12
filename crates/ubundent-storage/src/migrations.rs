//! Database migrations.

use rusqlite::Connection;
use ubundent_core::{CoreError, CoreResult};

/// Migration struct.
pub struct Migration {
    pub version: u32,
    pub name: &'static str,
    pub sql: &'static str,
}

/// All migrations in order.
pub const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "initial_schema",
    sql: include_str!("migrations/001_initial_schema.sql"),
}];

/// Run all pending migrations.
pub fn migrate(conn: &mut Connection) -> CoreResult<()> {
    // Create migrations table if not exists
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL,
            checksum TEXT NOT NULL
        )",
    )
    .map_err(|e| CoreError::Sqlite { source: e })?;

    // Get applied migrations
    let applied: Vec<u32> = {
        let mut stmt = conn
            .prepare("SELECT version FROM schema_migrations ORDER BY version")
            .map_err(|e| CoreError::Sqlite { source: e })?;
        let rows = stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| CoreError::Sqlite { source: e })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| CoreError::Sqlite { source: e })?
    };
    // stmt is dropped here

    // Run pending migrations
    for migration in MIGRATIONS {
        if applied.contains(&migration.version) {
            continue;
        }

        let tx = conn
            .transaction()
            .map_err(|e| CoreError::Sqlite { source: e })?;

        // Execute migration SQL
        tx.execute_batch(migration.sql)
            .map_err(|e| CoreError::Sqlite { source: e })?;

        // Record migration
        let checksum = compute_checksum(migration.sql);
        let applied_at = chrono::Utc::now().to_rfc3339();

        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at, checksum) VALUES (?, ?, ?, ?)",
            rusqlite::params![migration.version, migration.name, applied_at, checksum],
        ).map_err(|e| CoreError::Sqlite { source: e })?;

        tx.commit().map_err(|e| CoreError::Sqlite { source: e })?;
    }

    Ok(())
}

/// Compute checksum of migration SQL.
fn compute_checksum(sql: &str) -> String {
    use blake3::Hasher;
    let mut hasher = Hasher::new();
    hasher.update(sql.as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// Get current schema version.
pub fn current_version(conn: &Connection) -> CoreResult<u32> {
    let version: Option<u32> = conn
        .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| row.get(0))
        .map_err(|e| CoreError::Sqlite { source: e })
        .ok()
        .flatten();

    Ok(version.unwrap_or(0))
}
