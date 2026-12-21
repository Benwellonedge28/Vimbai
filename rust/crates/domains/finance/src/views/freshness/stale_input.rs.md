<!-- Stale input; planned design only, no implementation claimed. -->

# Ownership

This file owns Explicit stale cause and affected components.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Never replace stale evidence with an unqualified zero.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Stale input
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

**Proposed; NotRun.** **NotRun.** An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view. Module-specific expected behavior: Never replace stale evidence with an unqualified zero.
