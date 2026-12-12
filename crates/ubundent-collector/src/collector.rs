//! Process collector implementation.

use crate::procfs::ProcfsScanner;
use crate::supervised::SupervisedExecution;
use parking_lot::Mutex;
use std::sync::Arc;
use ubundent_core::{CollectionConfig, CoreResult, InvestigationId};

/// Main collector struct.
pub struct Collector {
    config: CollectionConfig,
    scanner: ProcfsScanner,
    supervised: Option<SupervisedExecution>,
    event_buffer: Arc<Mutex<Vec<ubundent_core::Event>>>,
}

impl Collector {
    /// Create a new collector.
    pub fn new(config: CollectionConfig) -> CoreResult<Self> {
        Ok(Self {
            config,
            scanner: ProcfsScanner::new(),
            supervised: None,
            event_buffer: Arc::new(Mutex::new(Vec::new())),
        })
    }

    /// Start collecting for an investigation.
    pub fn start(
        &mut self,
        _investigation_id: InvestigationId,
    ) -> CoreResult<()> {
        // TODO: Implement collection loop
        Ok(())
    }

    /// Stop collecting.
    pub fn stop(&mut self) -> CoreResult<()> {
        // TODO: Implement stop logic
        Ok(())
    }

    /// Get collected events.
    pub fn events(&self) -> Vec<ubundent_core::Event> {
        self.event_buffer.lock().clone()
    }
}
