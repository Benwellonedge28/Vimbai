# historical/historical_timezone.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The time zones hold every change since the first standard time.

<!-- Historical timezone coverage qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting qualified historical offsets and dataset suitability.

# Does not own

This file does not own legal claims about ambiguous past dates or updating source records.

# Invariants

Verified history may choose a qualified ruleset; an unavailable historical range must stay unsupported even when the modern zone is known.

# Integration

~~~text
Dataset edition and scoped historical query
   ↓
Historical timezone coverage qualification
   ↓
Historical time reader
~~~

# Scalability

Read only time transitions needed in bounded pages.

# Determinism

Freeze registry and historical recording/scope.

# Resource safety

Do not apply the current offset to pre-coverage dates.

# Errors

HistoricalUncovered and UnknownZone differ.

# Serialization

Carry zone ref, historical coverage range and result kind.

# Testing

**Proposed; NotRun.** Approved modern zone with no reform-era coverage cannot certify an earlier timestamp.
