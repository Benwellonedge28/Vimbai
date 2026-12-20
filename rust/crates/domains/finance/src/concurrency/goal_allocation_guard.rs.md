<!-- Goal allocation guard; planned design only, no implementation claimed. -->

# Ownership

This file owns Prevent modeled resource double-counting.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Distinct goals cannot claim the same restricted resource without an explicit overlap label.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Goal allocation guard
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

**Proposed; NotRun.** **NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Module-specific expected behavior: Distinct goals cannot claim the same restricted resource without an explicit overlap label.
