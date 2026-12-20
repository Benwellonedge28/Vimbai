<!-- Incremental reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Resume comparison from original scoped checkpoints.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

A retry cannot re-count a previously accepted observation.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Incremental reconciliation
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream source rows in pinned-cut order; expose coverage independently of numeric output.

# Determinism

Preserve exact Money, evidence roles, source revision, owner scope and stable ordering.

# Resource safety

Bound input pages and retained evidence by policy; scoped reads never authorize writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict or NotEvaluated.

# Serialization

Encode distinct original IDs, exact typed amounts, timestamps and status qualifiers.

# Testing

**Proposed; NotRun.** **NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts. Module-specific expected behavior: A retry cannot re-count a previously accepted observation.
