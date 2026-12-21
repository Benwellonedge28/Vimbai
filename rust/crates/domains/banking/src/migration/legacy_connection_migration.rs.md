<!-- Legacy connection migration; planned design only, no implementation claimed. -->

# Ownership

This file owns Legacy source descriptor reference only.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

No credentials handled and aliases remain distinguishable.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Legacy connection migration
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

**Proposed; NotRun.** **NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage. Module-specific expected behavior: No credentials handled and aliases remain distinguishable.
