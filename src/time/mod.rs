//! Timing and timestamp utilities.
//!
//! - [`TimeUse`] — multi-tag profiler (port of Node `XTimeUse`).
//! - [`now_millis`] / [`now_seconds`] / [`now_micros`] — current Unix timestamp.
//! - [`format_now_utc`] / [`format_now_local`] — `chrono`-style formatting of "now".
//! - [`format_timestamp_utc`] / [`format_timestamp_local`] — formatting of a Unix timestamp.

mod format;
mod time_use;

pub use format::{
    format_now_local, format_now_utc, format_timestamp_local, format_timestamp_utc, now_micros,
    now_millis, now_seconds,
};
pub use time_use::TimeUse;
