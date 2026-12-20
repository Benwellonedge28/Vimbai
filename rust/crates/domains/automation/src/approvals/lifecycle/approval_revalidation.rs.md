<!-- Current approval at protected handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns checking existing approval and recipient decision for exact revision.

# Does not own

This file does not own granting roles or sending notifications.

# Invariants

Changed content or revoked recipient blocks the handoff even when original approval persists.

# Integration

~~~text
Original approval and current scope
   ↓
Current approval at protected handoff
   ↓
Administrative handoff guard
~~~

# Scalability

Lookup exact revisions and recipient scope.

# Determinism

Bind current authority and selected draft revision.

# Resource safety

Suppress content and metadata on denial.

# Errors

ApprovalStale and RecipientRevoked differ internally.

# Serialization

Keep scoped decision refs and revision, not payload.

# Testing

**Proposed; NotRun.** Approve R1 then revise to R2 or revoke: no protected release.
