<!-- Approval evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped observation of review permission.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Recheck audience before disclosing evidence or existence.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Approval evidence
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

**Proposed; NotRun.** **NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope. Module-specific expected behavior: Recheck audience before disclosing evidence or existence.
