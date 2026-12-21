<!-- Scoped correction qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking candidate correction’s predecessor, reason and evidence binding.

# Does not own

This file does not own choosing the corrected value or posting.

# Invariants

Replays resolve original correction; different Book or incompatible cause blocks qualification.

# Integration

~~~text
Candidate and authoritative predecessor
   ↓
Scoped correction qualification
   ↓
Event registry writer
~~~

# Scalability

Resolve by scoped ID without global scans.

# Determinism

Pin original edition and identity.

# Resource safety

Avoid exposing foreign evidence IDs.

# Errors

ExactReplay, ReusedIdentityConflict and CauseMismatch differ.

# Serialization

Keep original intent, predecessor, reason and outcome.

# Testing

**Proposed; NotRun.** Retry accepted correction unchanged; cross-scope proof does not qualify.
