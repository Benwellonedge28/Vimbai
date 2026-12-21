<!-- Compute candidate movement with approved basis; planned design only, no implementation claimed. -->

# Ownership

This file owns compute candidate movement with approved basis for LeaseMeasurementCut, rate evidence and policy.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Candidate does not modify asset state or post

# Integration

~~~text
Scoped LeaseMeasurementCut, rate evidence and policy
   ↓
Compute candidate movement with approved basis
   ↓
Authorized interest accretion review
~~~

# Scalability

Use scoped interest accretion indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous interest accretion status.

# Serialization

Versioned scope, LeaseMeasurementCut, rate evidence and policy, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Missing eligible basis blocks successor amount.
