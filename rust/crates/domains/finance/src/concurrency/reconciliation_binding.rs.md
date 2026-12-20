<!-- Reconciliation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind reconciled result to immutable evaluation inputs.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Cannot reuse reconciled output on equal totals with different inputs.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Reconciliation binding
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

**Proposed; NotRun.** **NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Module-specific expected behavior: Cannot reuse reconciled output on equal totals with different inputs.
