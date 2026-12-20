<!-- Tax migration reference parity; planned design only, no implementation claimed. -->

# Ownership

This file owns capturing taxpayer, period and obligation mismatches during staged comparison.

# Does not own

This file does not own activating migration or issuing fresh assessments.

# Invariants

Equal totals cannot cover swapped taxpayers. Existing views remain intact until explicit reconciliation qualifies.

# Integration

~~~text
Frozen source and staged records
   ↓
Tax migration reference parity
   ↓
Tax migration gate
~~~

# Scalability

Page ordered exact mappings and bounded diagnostics.

# Determinism

Pin both snapshots and evidence mapping revision.

# Resource safety

Do not expose sensitive cross-scope records in exported comparisons.

# Errors

TaxpayerMismatch and IncompleteVerification differ.

# Serialization

Record scoped expected/actual refs, cutoff and disposition.

# Testing

**Proposed; NotRun.** Swap taxpayers while totals stay equal; migration blocks and origination stays unchanged.
