<!-- Present capacity as scoped read-only estimate; planned design only, no implementation claimed. -->

# Ownership

This file owns present capacity as scoped read-only estimate for FacilityCut, authorized ceiling and qualified utilizations.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No lending or using credit authorized by projection

# Integration

~~~text
Scoped FacilityCut, authorized ceiling and qualified utilizations
   ↓
Present capacity as scoped read-only estimate
   ↓
Authorized available credit review
~~~

# Scalability

Use scoped available credit indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous available credit status.

# Serialization

Versioned scope, FacilityCut, authorized ceiling and qualified utilizations, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Missing compatible balance yields unavailable.
