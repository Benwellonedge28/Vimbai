<!-- Reconciliation finalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns Read qualification for closed workflow.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Closure requires evidence coverage and exact review edition.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Reconciliation finalisation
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

**Proposed; NotRun.** **NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Module-specific expected behavior: Closure requires evidence coverage and exact review edition.
