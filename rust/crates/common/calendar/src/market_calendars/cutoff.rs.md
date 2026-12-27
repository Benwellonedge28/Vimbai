# market_calendars/cutoff.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No market is traded on. Its first user is Investment.

<!-- Versioned market cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns operation-specific session cutoff and inclusion mode.

# Does not own

This file does not own market closure authority or business deadline policy.

# Invariants

Shortened session keeps exact qualified cutoff and explicit inclusion mode. Missing calendar coverage is neither open nor closed.

# Integration

~~~text
Approved market session
   ↓
Versioned market cutoff
   ↓
Eligibility and scheduling
~~~

# Scalability

Seek matching scoped session without loading all history.

# Determinism

Pin zone, cutoff, instant and inclusion rule.

# Resource safety

Safe Rust and checked exact time conversions, no ambient zone.

# Errors

MissingSession, UnsupportedZone, InvalidCutoff.

# Serialization

Session and edition, instant and inclusion mode.

# Testing

**Proposed; NotRun.** Noon exclusive rejects exactly noon, inclusive admits noon at the same qualified session.
