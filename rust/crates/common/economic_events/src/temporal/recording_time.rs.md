## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `temporal/knowledge_time.rs`, `temporal/occurrence_time.rs`; the rest waits for a user that needs it.

<!-- Recorded cutoff for economic corrections; planned design only, no implementation claimed. -->

# Ownership

This file owns binding the immutable time at which accepted evidence became known.

# Does not own

This file does not own changing occurrence time or giving retroactive disclosure.

# Invariants

A later-recorded correction can be effective earlier without rewriting an earlier knowledge-cut view. Exact replay resolves the original record.

# Integration

~~~text
Qualified original fact and append-only correction receipt
   ↓
Recorded cutoff for economic corrections
   ↓
As-of event readers
~~~

# Scalability

Index by immutable recording interval and scope.

# Determinism

Freeze owner clock/evidence revision and exact cutoff.

# Resource safety

Never make future knowledge appear in a past query.

# Errors

RecordingUnavailable, EvidenceConflict and CutoffExcluded differ.

# Serialization

Store original recorded time, successor recorded time and explicit effective time separately.

# Testing

**Proposed; NotRun.** Observed six before correction and five after recording; older view still resolves six at its cutoff.
