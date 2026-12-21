<!-- Currency tolerance; planned design only, no implementation claimed. -->

# Ownership

This file owns Currency qualification, not arbitrary proximity.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Only exact currency or explicitly declared conversion view allowed.

# Integration

~~~text
Qualified original bank evidence, authenticated review metadata and authorized scope
   ↓
Currency tolerance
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

**Proposed; NotRun.** **NotRun.** Two USD 30 statement rows share a reference; without independent distinguishing evidence no automatic choice is made. An existing accepted match prevents replay from assigning the same entry again. Module-specific expected behavior: Only exact currency or explicitly declared conversion view allowed.
