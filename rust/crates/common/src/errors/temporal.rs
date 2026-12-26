//! Failures of dates and times.

failure_family! {
    /// A date or time that cannot be used as it stands. An unclear one is never settled by guessing.
    TemporalError {
        InvalidDate = "temporal.invalid_date", Temporal, "no such date";
        InvalidTime = "temporal.invalid_time", Temporal, "no such time of day";
        InvalidOffset = "temporal.invalid_offset", Temporal, "not a possible offset from UTC";
        /// The end is before the start.
        InvalidInterval = "temporal.invalid_interval", Temporal, "the end is before the start";
        OutOfRange = "temporal.out_of_range", Temporal, "outside the dates that can be held";
        /// The clocks went back, so this local time happened twice.
        Ambiguous = "temporal.ambiguous", Temporal, "this local time happened twice";
        /// The clocks went forward, so this local time never happened.
        Nonexistent = "temporal.nonexistent", Temporal, "this local time was skipped";
        ClockUnavailable = "temporal.clock_unavailable", Temporal, "the clock could not be read";
    }
}
