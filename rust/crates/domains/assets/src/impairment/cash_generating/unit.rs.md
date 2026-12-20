<!-- Bind reporting unit to exact assets; planned design only, no implementation claimed. -->

# Ownership

This file owns bind reporting unit to exact assets for AssessmentUnitId and scoped component map.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Do not replace mapped asset by equivalent total

# Integration

~~~text
Scoped AssessmentUnitId and scoped component map
   ↓
Bind reporting unit to exact assets
   ↓
Authorized unit review
~~~

# Scalability

Use scoped unit indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous unit status.

# Serialization

Versioned scope, AssessmentUnitId and scoped component map, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Swap of same-valued members fails readback.
