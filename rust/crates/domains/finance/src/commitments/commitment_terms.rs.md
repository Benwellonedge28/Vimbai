<!-- Commitment terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Dated amount and restrictions.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Keep maximum and minimum terms separate from actual recognized obligations.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Commitment terms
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

**Proposed; NotRun.** **NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Module-specific expected behavior: Keep maximum and minimum terms separate from actual recognized obligations.
