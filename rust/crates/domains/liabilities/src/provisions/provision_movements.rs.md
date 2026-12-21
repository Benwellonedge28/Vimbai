<!-- Read recorded provision changes at frozen cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read recorded provision changes at frozen cut for LedgerEvidenceState, recorded revision and source facts.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Backdated new facts don't change previous recorded view

# Integration

~~~text
Scoped LedgerEvidenceState, recorded revision and source facts
   ↓
Read recorded provision changes at frozen cut
   ↓
Authorized provision movements review
~~~

# Scalability

Use scoped provision movements indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous provision movements status.

# Serialization

Versioned scope, LedgerEvidenceState, recorded revision and source facts, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Original report stays intact.
