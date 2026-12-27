# provenance/publication.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No official list of holidays or other calendar data is taken from outside. The only outside data, the time zones, comes with the program. Whom to take holidays from is an open question for the owner.

<!-- Publication in calendar; planned design only, no implementation claimed. -->

# Ownership

This file owns the publication rule and qualification boundary within provenance. The pinned owner design declares `src/provenance/publication.rs` at line 890.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Capture publication timestamp and coverage with applicable effective dates distinct. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct. A closure edition published Tuesday becomes effective Friday. A Wednesday calculation may describe the publication without treating Friday status as already effective.

# Integration

~~~text
Approved calendar data owners
   ↓
Publication in calendar
   ↓
Calendar evidence qualification
~~~

# Scalability

No semantic limit is imposed on eligible provenance records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, authorized namespace and stable definition identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Validate in isolated staged state with bounded decoding; only a fully qualified durable edition can activate.

# Errors

Use typed SourceUnapproved / ConflictingDefinition / SnapshotMissing / ActivationBlocked outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `source_ref`, `issuer_ref`, `edition`, `scope`, `license`, `status`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** A closure edition published Tuesday becomes effective Friday. A Wednesday calculation may describe the publication without treating Friday status as already effective.
