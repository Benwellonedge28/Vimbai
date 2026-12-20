<!-- Commitment view; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized commitment details.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Withheld details cannot leak via approximate amount or count.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Commitment view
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

**Proposed; NotRun.** **NotRun.** Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name. Module-specific expected behavior: Withheld details cannot leak via approximate amount or count.
