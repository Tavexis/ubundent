//! Database connection and management.

use rusqlite::{Connection, OpenFlags};
use std::path::Path;
use ubundent_core::{Config, CoreError, CoreResult};

/// Database connection wrapper.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open a database connection.
    pub fn open(config: &Config) -> CoreResult<Self> {
        let path = &config.database.path;

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| CoreError::Io { source: e })?;
        }

        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_URI;

        let conn = Connection::open_with_flags(path, flags)
            .map_err(|e| CoreError::Sqlite { source: e })?;

        // Configure database
        if config.database.wal_mode {
            conn.execute("PRAGMA journal_mode = WAL", [])
                .map_err(|e| CoreError::Sqlite { source: e })?;
        }
        if config.database.foreign_keys {
            conn.execute("PRAGMA foreign_keys = ON", [])
                .map_err(|e| CoreError::Sqlite { source: e })?;
        }
        conn.execute(&format!("PRAGMA busy_timeout = {}", config.database.busy_timeout_ms), [])
            .map_err(|e| CoreError::Sqlite { source: e })?;
        conn.execute(&format!("PRAGMA cache_size = {}", config.database.cache_size), [])
            .map_err(|e| CoreError::Sqlite { source: e })?;
        conn.execute(&format!("PRAGMA synchronous = {}", config.database.synchronous), [])
            .map_err(|e| CoreError::Sqlite { source: e })?;

        Ok(Self { conn })
    }

    /// Get the underlying connection.
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Get a mutable reference to the connection.
    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    /// Execute a batch of SQL statements.
    pub fn execute_batch(
        &self,
        sql: &str,
    ) -> CoreResult<()> {
        self.conn
            .execute_batch(sql)
            .map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(())
    }

    /// Check database integrity.
    pub fn integrity_check(&self) -> CoreResult<bool> {
        let result: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(result == "ok")
    }

    /// Create a backup.
    pub fn backup(
        &self,
        dest_path: &Path,
    ) -> CoreResult<()> {
        let mut dest = Connection::open(dest_path).map_err(|e| CoreError::Sqlite { source: e })?;
        let backup = rusqlite::backup::Backup::new(&self.conn, &mut dest)
            .map_err(|e| CoreError::Sqlite { source: e })?;
        backup
            .run_to_completion(5, std::time::Duration::from_millis(100), None)
            .map_err(|e| CoreError::Sqlite { source: e })?;
        Ok(())
    }
}
