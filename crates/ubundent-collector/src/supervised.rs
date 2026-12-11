//! Supervised execution implementation.

use std::process::{Command, Stdio};
use ubundent_core::{CoreResult, InvestigationId, Pid};

/// Supervised execution handle.
pub struct SupervisedExecution {
    child: Option<std::process::Child>,
    investigation_id: InvestigationId,
    root_pid: Pid,
}

impl SupervisedExecution {
    /// Create a new supervised execution.
    pub fn new(investigation_id: InvestigationId) -> Self {
        Self {
            child: None,
            investigation_id,
            root_pid: Pid::new(0),
        }
    }

    /// Spawn a process under supervision.
    pub fn spawn(&mut self, program: &str, args: &[String]) -> CoreResult<Pid> {
        let mut cmd = Command::new(program);
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn()?;
        let pid = Pid::new(child.id() as i32);
        self.root_pid = pid;
        self.child = Some(child);

        Ok(pid)
    }

    /// Wait for the process to complete.
    pub fn wait(&mut self) -> CoreResult<std::process::ExitStatus> {
        if let Some(mut child) = self.child.take() {
            let status = child.wait()?;
            Ok(status)
        } else {
            Err(ubundent_core::CoreError::other("no child process to wait for"))
        }
    }

    /// Get the root PID.
    pub fn root_pid(&self) -> Pid {
        self.root_pid
    }

    /// Get the investigation ID.
    pub fn investigation_id(&self) -> InvestigationId {
        self.investigation_id
    }
}