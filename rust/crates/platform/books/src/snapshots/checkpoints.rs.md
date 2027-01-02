<!-- Recorded recovery read cut; planned design only, no implementation claimed. -->

# Ownership

This file owns recorded recovery read cut for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Checkpoint does not restore revoked write access.

# Integration

~~~text
Scoped recorded recovery read cut evidence
   ↓
Recorded recovery read cut
   ↓
Book view restricted to recorded recovery read cut
~~~

# Scalability

Load only the required keyed recorded recovery read cut rows at the requested cutoff.

# Determinism

Pin scope and version for recorded recovery read cut and retain old Book revisions.

# Resource safety

Do not expose recorded recovery read cut rows from a foreign Book or act on missing evidence.

# Errors

MissingCheckpointsEvidence, WrongBook.

# Serialization

Version recorded recovery read cut with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Recover yesterday's historical view under permitted access only, no posting.

## As built, 2027-01-02

Built in `checkpoints.rs`. Tested by `a_checkpoint_does_not_restore_a_revoked_writer`.
