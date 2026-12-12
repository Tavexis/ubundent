//! Procfs scanner implementation.

use procfs::process::Process;
use std::collections::HashMap;
use ubundent_core::{CoreError, CoreResult, MonoTime, Pid, ProcessIdentity, ProcessState};

/// Procfs scanner for process observation.
pub struct ProcfsScanner {
    boot_id: String,
    last_seen: HashMap<Pid, ProcessIdentity>,
}

impl ProcfsScanner {
    /// Create a new procfs scanner.
    pub fn new() -> Self {
        let boot_id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .unwrap_or_else(|_| "unknown".to_string())
            .trim()
            .to_string();

        Self { boot_id, last_seen: HashMap::new() }
    }

    /// Scan all processes.
    pub fn scan(&mut self) -> CoreResult<Vec<ProcessSnapshot>> {
        let mut snapshots = Vec::new();

        for entry in std::fs::read_dir("/proc").map_err(|e| CoreError::Io { source: e })? {
            let entry = entry.map_err(|e| CoreError::Io { source: e })?;
            let name = entry.file_name();
            let name_str = name.to_string_lossy();

            if let Ok(pid) = name_str.parse::<i32>() {
                if let Ok(process) = Process::new(pid) {
                    if let Ok(snapshot) = self.process_to_snapshot(process) {
                        snapshots.push(snapshot);
                    }
                }
            }
        }

        Ok(snapshots)
    }

    /// Convert procfs process to snapshot.
    fn process_to_snapshot(
        &self,
        process: Process,
    ) -> CoreResult<ProcessSnapshot> {
        let stat = process
            .stat()
            .map_err(|e| CoreError::other(format!("procfs stat error: {}", e)))?;
        let pid = Pid::new(stat.pid);

        let start_time = MonoTime::from_nanos((stat.starttime as u64) * 1_000_000); // Convert to nanoseconds

        let identity =
            ProcessIdentity::new(pid, start_time, ubundent_core::BootId::new(self.boot_id.clone()));

        // Convert process state from procfs char to our ProcessState enum
        let state = ProcessState::from_char(stat.state);

        // Convert environment from OsString to String
        let environ = process
            .environ()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(k, v)| {
                k.to_str()
                    .and_then(|ks| v.to_str().map(|vs| (ks.to_string(), vs.to_string())))
            })
            .collect();

        Ok(ProcessSnapshot {
            identity,
            state,
            ppid: stat.ppid,
            cmdline: process.cmdline().unwrap_or_default(),
            cwd: process.cwd().ok(),
            environ,
        })
    }
}

/// Process snapshot from procfs.
#[derive(Debug, Clone)]
pub struct ProcessSnapshot {
    pub identity: ProcessIdentity,
    pub state: ubundent_core::ProcessState,
    pub ppid: i32,
    pub cmdline: Vec<String>,
    pub cwd: Option<std::path::PathBuf>,
    pub environ: std::collections::HashMap<String, String>,
}

impl Default for ProcfsScanner {
    fn default() -> Self {
        Self::new()
    }
}
