//! Time handling for UBUNDENT.
//!
//! Provides monotonic timestamps for duration/ordering calculations and
//! wall-clock timestamps for human-readable display.

use crate::error::{CoreError, CoreResult};
use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::ops::{Add, Sub};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Monotonic timestamp in nanoseconds since system boot.
///
/// Used for:
/// - Event ordering within a boot session
/// - Duration calculations
/// - Causal analysis (temporal precedence)
///
/// NOT comparable across different boot sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct MonoTime(pub u64);

impl MonoTime {
    /// Create a new MonoTime from nanoseconds since boot.
    pub const fn new(nanos: u64) -> Self {
        Self(nanos)
    }

    /// Get the current monotonic time.
    pub fn now() -> Self {
        let now = std::time::Instant::now();
        // Convert to nanoseconds since boot
        // Note: Instant is opaque, but we can use SystemTime for boot-relative time
        // On Linux, we read from /proc/uptime or use clock_gettime(CLOCK_MONOTONIC)
        Self::from_instant(now)
    }

    /// Create from std::time::Instant (approximate).
    fn from_instant(instant: std::time::Instant) -> Self {
        // Use SystemTime to get boot-relative time
        // This is a best-effort conversion
        let elapsed = instant.elapsed();
        // We can't directly get absolute monotonic time from Instant
        // Use a fallback: read from /proc/uptime on Linux
        #[cfg(target_os = "linux")]
        {
            Self::from_linux_monotonic().unwrap_or_else(|_| Self(elapsed.as_nanos() as u64))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Self(elapsed.as_nanos() as u64)
        }
    }

    /// Read monotonic time from Linux /proc/uptime.
    #[cfg(target_os = "linux")]
    fn from_linux_monotonic() -> CoreResult<Self> {
        use std::fs;
        let content =
            fs::read_to_string("/proc/uptime").map_err(|e| CoreError::Io { source: e })?;
        let uptime_secs: f64 = content
            .split_whitespace()
            .next()
            .ok_or_else(|| CoreError::InvalidTimestamp {
                reason: "failed to parse /proc/uptime".to_string(),
            })?
            .parse()
            .map_err(|_| CoreError::InvalidTimestamp {
                reason: "failed to parse uptime value".to_string(),
            })?;
        Ok(Self((uptime_secs * 1_000_000_000.0) as u64))
    }

    /// Create from nanoseconds since boot.
    pub fn from_nanos(nanos: u64) -> Self {
        Self(nanos)
    }

    /// Create from microseconds since boot.
    pub fn from_micros(micros: u64) -> Self {
        Self(micros * 1_000)
    }

    /// Create from milliseconds since boot.
    pub fn from_millis(millis: u64) -> Self {
        Self(millis * 1_000_000)
    }

    /// Create from seconds since boot.
    pub fn from_secs(secs: u64) -> Self {
        Self(secs * 1_000_000_000)
    }

    /// Get nanoseconds since boot.
    pub fn as_nanos(&self) -> u64 {
        self.0
    }

    /// Get microseconds since boot.
    pub fn as_micros(&self) -> u64 {
        self.0 / 1_000
    }

    /// Get milliseconds since boot.
    pub fn as_millis(&self) -> u64 {
        self.0 / 1_000_000
    }

    /// Get seconds since boot.
    pub fn as_secs(&self) -> u64 {
        self.0 / 1_000_000_000
    }

    /// Get as Duration.
    pub fn as_duration(&self) -> Duration {
        Duration::from_nanos(self.0)
    }

    /// Check if this timestamp is valid (non-zero).
    pub fn is_valid(&self) -> bool {
        self.0 != 0
    }

    /// Saturating addition.
    pub fn saturating_add(
        &self,
        other: Duration,
    ) -> Self {
        Self(self.0.saturating_add(other.as_nanos() as u64))
    }

    /// Saturating subtraction.
    pub fn saturating_sub(
        &self,
        other: Duration,
    ) -> Self {
        Self(self.0.saturating_sub(other.as_nanos() as u64))
    }

    /// Difference between two monotonic times (returns Duration).
    pub fn duration_since(
        &self,
        earlier: MonoTime,
    ) -> Duration {
        Duration::from_nanos(self.0.saturating_sub(earlier.0))
    }
}

impl Add<Duration> for MonoTime {
    type Output = Self;
    fn add(
        self,
        rhs: Duration,
    ) -> Self::Output {
        Self(self.0.saturating_add(rhs.as_nanos() as u64))
    }
}

impl Sub<Duration> for MonoTime {
    type Output = Self;
    fn sub(
        self,
        rhs: Duration,
    ) -> Self::Output {
        Self(self.0.saturating_sub(rhs.as_nanos() as u64))
    }
}

impl Sub<MonoTime> for MonoTime {
    type Output = Duration;
    fn sub(
        self,
        rhs: MonoTime,
    ) -> Self::Output {
        Duration::from_nanos(self.0.saturating_sub(rhs.0))
    }
}

impl fmt::Display for MonoTime {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}ns", self.0)
    }
}

impl Serialize for MonoTime {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u64(self.0)
    }
}

impl<'de> Deserialize<'de> for MonoTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let nanos = u64::deserialize(deserializer)?;
        Ok(Self(nanos))
    }
}

/// Wall-clock timestamp (UTC).
///
/// Used for:
/// - Human-readable display
/// - Cross-machine correlation (with caveats)
/// - User-facing timestamps
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WallTime(pub DateTime<Utc>);

impl WallTime {
    /// Create a new WallTime from DateTime<Utc>.
    pub const fn new(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    /// Get current wall-clock time.
    pub fn now() -> Self {
        Self(Utc::now())
    }

    /// Create from Unix timestamp (seconds).
    pub fn from_unix_secs(secs: i64) -> Self {
        Self(
            Utc.timestamp_opt(secs, 0)
                .single()
                .expect("valid timestamp"),
        )
    }

    /// Create from Unix timestamp (milliseconds).
    pub fn from_unix_millis(millis: i64) -> Self {
        let secs = millis / 1000;
        let nanos = ((millis % 1000) * 1_000_000) as u32;
        Self(
            Utc.timestamp_opt(secs, nanos)
                .single()
                .expect("valid timestamp"),
        )
    }

    /// Create from Unix timestamp (nanoseconds).
    pub fn from_unix_nanos(nanos: i64) -> Self {
        let secs = nanos / 1_000_000_000;
        let nanos_part = (nanos % 1_000_000_000) as u32;
        Self(
            Utc.timestamp_opt(secs, nanos_part)
                .single()
                .expect("valid timestamp"),
        )
    }

    /// Create from SystemTime.
    pub fn from_system_time(st: SystemTime) -> Self {
        let duration = st.duration_since(UNIX_EPOCH).unwrap_or_default();
        Self::from_unix_nanos(duration.as_nanos() as i64)
    }

    /// Get inner DateTime<Utc>.
    pub fn inner(&self) -> DateTime<Utc> {
        self.0
    }

    /// Get Unix timestamp (seconds).
    pub fn unix_secs(&self) -> i64 {
        self.0.timestamp()
    }

    /// Get Unix timestamp (milliseconds).
    pub fn unix_millis(&self) -> i64 {
        self.0.timestamp_millis()
    }

    /// Get Unix timestamp (nanoseconds).
    pub fn unix_nanos(&self) -> i64 {
        self.0.timestamp_nanos_opt().unwrap_or(0)
    }

    /// Format as RFC3339 string.
    pub fn to_rfc3339(&self) -> String {
        self.0.to_rfc3339()
    }

    /// Format as ISO 8601 string.
    pub fn to_iso8601(&self) -> String {
        self.0.format("%Y-%m-%dT%H:%M:%S%.fZ").to_string()
    }

    /// Format for display (human-readable).
    pub fn to_display(&self) -> String {
        self.0.format("%Y-%m-%d %H:%M:%S%.3f UTC").to_string()
    }
}

impl fmt::Display for WallTime {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.to_rfc3339())
    }
}

impl Serialize for WallTime {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_rfc3339())
    }
}

impl<'de> Deserialize<'de> for WallTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let dt = DateTime::parse_from_rfc3339(&s)
            .map_err(serde::de::Error::custom)?
            .with_timezone(&Utc);
        Ok(Self(dt))
    }
}

/// System boot identifier.
///
/// Used to correlate monotonic timestamps across processes
/// and detect cross-boot comparisons.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BootId(pub String);

impl BootId {
    /// Create a new BootId from string.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Read the current boot ID from Linux /proc/sys/kernel/random/boot_id.
    #[cfg(target_os = "linux")]
    pub fn current() -> CoreResult<Self> {
        use std::fs;
        let content = fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .map_err(|e| CoreError::Io { source: e })?;
        let id = content.trim().to_string();
        if id.len() != 36 {
            return Err(CoreError::InvalidTimestamp {
                reason: format!("invalid boot_id length: {}", id.len()),
            });
        }
        Ok(Self(id))
    }

    /// Get a placeholder boot ID for non-Linux or testing.
    #[cfg(not(target_os = "linux"))]
    pub fn current() -> CoreResult<Self> {
        Ok(Self("00000000-0000-0000-0000-000000000000".to_string()))
    }

    /// Get the inner string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BootId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Combined timestamp with both monotonic and wall-clock time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DualTimestamp {
    /// Wall-clock time (UTC).
    pub wall: WallTime,
    /// Monotonic time (nanoseconds since boot).
    pub mono: MonoTime,
    /// Boot ID for correlation.
    pub boot_id: BootId,
}

impl DualTimestamp {
    /// Create a new dual timestamp.
    pub fn new(
        wall: WallTime,
        mono: MonoTime,
        boot_id: BootId,
    ) -> Self {
        Self { wall, mono, boot_id }
    }

    /// Create current dual timestamp.
    pub fn now() -> CoreResult<Self> {
        let boot_id = BootId::current()?;
        Ok(Self { wall: WallTime::now(), mono: MonoTime::now(), boot_id })
    }

    /// Check if two timestamps are from the same boot session.
    pub fn same_boot(
        &self,
        other: &DualTimestamp,
    ) -> bool {
        self.boot_id == other.boot_id
    }

    /// Compare monotonic times (only valid if same boot).
    pub fn mono_cmp(
        &self,
        other: &DualTimestamp,
    ) -> Option<std::cmp::Ordering> {
        if self.same_boot(other) {
            Some(self.mono.cmp(&other.mono))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_mono_time_arithmetic() {
        let t1 = MonoTime::from_millis(1000);
        let t2 = MonoTime::from_millis(2000);
        let diff = t2 - t1;
        assert_eq!(diff.as_millis(), 1000);

        let t3 = t1 + Duration::from_millis(500);
        assert_eq!(t3.as_millis(), 1500);
    }

    #[test]
    fn test_mono_time_ordering() {
        let t1 = MonoTime::from_nanos(100);
        let t2 = MonoTime::from_nanos(200);
        assert!(t1 < t2);
        assert!(t2 > t1);
    }

    #[test]
    fn test_wall_time_creation() {
        let wt = WallTime::from_unix_secs(1_700_000_000);
        assert_eq!(wt.unix_secs(), 1_700_000_000);
    }

    #[test]
    fn test_wall_time_serialization() {
        let wt = WallTime::from_unix_secs(1_700_000_000);
        let json = serde_json::to_string(&wt).unwrap();
        let wt2: WallTime = serde_json::from_str(&json).unwrap();
        assert_eq!(wt, wt2);
    }

    #[test]
    fn test_mono_time_serialization() {
        let mt = MonoTime::from_millis(12345);
        let json = serde_json::to_string(&mt).unwrap();
        let mt2: MonoTime = serde_json::from_str(&json).unwrap();
        assert_eq!(mt, mt2);
    }

    #[test]
    fn test_dual_timestamp_same_boot() {
        let boot_id = BootId::new("test-boot-id");
        let t1 = DualTimestamp::new(WallTime::now(), MonoTime::from_millis(1000), boot_id.clone());
        let t2 = DualTimestamp::new(WallTime::now(), MonoTime::from_millis(2000), boot_id);
        assert!(t1.same_boot(&t2));
        assert_eq!(t1.mono_cmp(&t2), Some(std::cmp::Ordering::Less));
    }

    #[test]
    fn test_dual_timestamp_different_boot() {
        let t1 =
            DualTimestamp::new(WallTime::now(), MonoTime::from_millis(1000), BootId::new("boot-1"));
        let t2 =
            DualTimestamp::new(WallTime::now(), MonoTime::from_millis(2000), BootId::new("boot-2"));
        assert!(!t1.same_boot(&t2));
        assert_eq!(t1.mono_cmp(&t2), None);
    }
}
