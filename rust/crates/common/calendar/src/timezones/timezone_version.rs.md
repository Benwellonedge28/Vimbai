# timezones/timezone_version.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The edition is in `timezones/iana/tzdb_version.rs`. One edition is built in at a time. Records keep days, so a new edition changes none that were written down.

<!-- Frozen timezone edition reference; planned design only, no implementation claimed. -->

# Ownership

This file owns identifying immutable zone transitions used in resolved historical values.

# Does not own

This file does not own activating datasets or overwriting existing timestamps.

# Invariants

New active datasets do not change old timezone edition references. Missing pinned revision remains unavailable.

# Integration

~~~text
Qualified timezone dataset and edition
   ↓
Frozen timezone edition reference
   ↓
Zone resolution and replay
~~~

# Scalability

Resolve exact version with bounded reads.

# Determinism

Keep effective and recorded dataset times separate.

# Resource safety

Do not substitute current rules when history is missing.

# Errors

EditionUnavailable and EditionConflict differ.

# Serialization

Serialize canonical zone ID and frozen dataset edition.

# Testing

**Proposed; NotRun.** Reader pinned S1 reproduces original output after S2 activates.
