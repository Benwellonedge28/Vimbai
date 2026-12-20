<!-- Exception assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns Historical scoped reviewer assignment.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Being named reviewer does not grant ongoing read permission.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Exception assignment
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

**Proposed; NotRun.** **NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope. Module-specific expected behavior: Being named reviewer does not grant ongoing read permission.
