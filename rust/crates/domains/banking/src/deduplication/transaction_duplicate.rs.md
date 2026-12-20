<!-- Transaction duplicate; planned design only, no implementation claimed. -->

# Ownership

This file owns Transaction occurrence duplicate classification.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Same value/reference without shared authoritative source ID is insufficient.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Transaction duplicate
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

**Proposed; NotRun.** **NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Module-specific expected behavior: Same value/reference without shared authoritative source ID is insufficient.
