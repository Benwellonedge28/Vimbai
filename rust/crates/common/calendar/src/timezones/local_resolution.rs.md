# timezones/local_resolution.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which moment a time on the wall is: once, twice, or never. Nobody chooses for the caller.

| Rule | Where it is tested |
| --- | --- |
| An hour can come twice or never | `an_hour_can_come_twice_or_never` |

<!-- Scoped local-time resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving local civil time to qualified candidate instants from an admitted transition record.

# Does not own

This file does not own choosing an unrequested fold preference or inventing history.

# Invariants

A fold may yield multiple candidates, gap none, and unavailable source history neither. Allow selection only by explicit policy.

# Integration

~~~text
Local civil fields, zone and dataset cut
   ↓
Scoped local-time resolution
   ↓
Zoned-date reader
~~~

# Scalability

Index exact relevant transitions and bound scans.

# Determinism

Pin dataset and order candidates by exact instant.

# Resource safety

Do not fall back to host zone on missing history.

# Errors

Gap, Fold and OutsideCoverage differ.

# Serialization

Store zone edition, local fields and typed ordered candidates.

# Testing

**Proposed; NotRun.** Synthetic Zone/Test fold yields 00:30Z and 01:30Z and gap yields none.
