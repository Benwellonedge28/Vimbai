<!-- Separate approved capacity from outstanding principal; planned design only, no implementation claimed. -->

# Ownership

This file owns separate approved capacity from outstanding principal for FacilityTermsRef and confirmed balances.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Available capacity isn't drawn asset or cash

# Integration

~~~text
Scoped FacilityTermsRef and confirmed balances
   ↓
Separate approved capacity from outstanding principal
   ↓
Authorized credit facility review
~~~

# Scalability

Use scoped credit facility indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous credit facility status.

# Serialization

Versioned scope, FacilityTermsRef and confirmed balances, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD report separate from unrelated ZWG exposure.
