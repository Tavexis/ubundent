//! Temporal analysis engine.

use std::collections::HashMap;
use std::time::Duration;
use ubundent_core::{Event, EventId, EventType, MonoTime};

/// Temporal analysis context.
pub struct TemporalAnalyzer {
    events: Vec<Event>,
    event_index: HashMap<EventId, usize>,
}

impl TemporalAnalyzer {
    /// Create a new temporal analyzer.
    pub fn new(events: Vec<Event>) -> Self {
        let mut event_index = HashMap::new();
        for (i, event) in events.iter().enumerate() {
            event_index.insert(event.id, i);
        }
        Self { events, event_index }
    }

    /// Get events in time range.
    pub fn events_in_range(
        &self,
        start: MonoTime,
        end: MonoTime,
    ) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| e.timestamp_mono >= start && e.timestamp_mono <= end)
            .collect()
    }

    /// Get events for a specific process.
    pub fn events_for_process(
        &self,
        process_id: &ubundent_core::ProcessIdentity,
    ) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| e.process.as_ref() == Some(process_id))
            .collect()
    }

    /// Get events by type.
    pub fn events_by_type(
        &self,
        event_type: EventType,
    ) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| e.event_type == event_type)
            .collect()
    }

    /// Find events preceding a given event.
    pub fn preceding_events(
        &self,
        event_id: EventId,
        window: MonoTime,
    ) -> Vec<&Event> {
        if let Some(&idx) = self.event_index.get(&event_id) {
            let event = &self.events[idx];
            let window_start = event.timestamp_mono.saturating_sub(window.as_duration());
            self.events_in_range(window_start, event.timestamp_mono)
        } else {
            Vec::new()
        }
    }

    /// Find events following a given event.
    pub fn following_events(
        &self,
        event_id: EventId,
        window: MonoTime,
    ) -> Vec<&Event> {
        if let Some(&idx) = self.event_index.get(&event_id) {
            let event = &self.events[idx];
            let window_end = event.timestamp_mono.saturating_add(window.as_duration());
            self.events_in_range(event.timestamp_mono, window_end)
        } else {
            Vec::new()
        }
    }

    /// Get process lifecycle events (start, exit, disappear).
    pub fn process_lifecycle(
        &self,
        process_id: &ubundent_core::ProcessIdentity,
    ) -> ProcessLifecycle<'_> {
        let events = self.events_for_process(process_id);
        let mut lifecycle = ProcessLifecycle::default();

        for event in events {
            match event.event_type {
                EventType::ProcessStarted => lifecycle.started = Some(event),
                EventType::ProcessExited => lifecycle.exited = Some(event),
                EventType::ProcessDisappeared => lifecycle.disappeared = Some(event),
                EventType::ProcessObserved => lifecycle.observations.push(event),
                EventType::ResourceSnapshot => lifecycle.snapshots.push(event),
                _ => {}
            }
        }

        lifecycle
    }

    /// Detect gaps in event collection.
    pub fn detect_gaps(
        &self,
        max_interval: Duration,
    ) -> Vec<CollectionGap> {
        let mut gaps = Vec::new();

        for i in 1..self.events.len() {
            let prev = &self.events[i - 1];
            let curr = &self.events[i];

            if curr.timestamp_mono > prev.timestamp_mono + max_interval {
                gaps.push(CollectionGap {
                    start: prev.timestamp_mono,
                    end: curr.timestamp_mono,
                    duration: curr.timestamp_mono - prev.timestamp_mono,
                    prev_event_id: prev.id,
                    next_event_id: curr.id,
                });
            }
        }

        gaps
    }
}

/// Process lifecycle summary.
#[derive(Debug, Default)]
pub struct ProcessLifecycle<'a> {
    pub started: Option<&'a Event>,
    pub exited: Option<&'a Event>,
    pub disappeared: Option<&'a Event>,
    pub observations: Vec<&'a Event>,
    pub snapshots: Vec<&'a Event>,
}

/// Collection gap detection result.
#[derive(Debug, Clone)]
pub struct CollectionGap {
    pub start: MonoTime,
    pub end: MonoTime,
    pub duration: Duration,
    pub prev_event_id: EventId,
    pub next_event_id: EventId,
}
