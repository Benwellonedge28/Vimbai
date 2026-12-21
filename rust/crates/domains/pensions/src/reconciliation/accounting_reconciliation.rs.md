<!-- Keep reported benefit and Ledger status disjoint; planned design only, no implementation claimed. -->

# Ownership

This file owns keep reported benefit and ledger status disjoint for BenefitCut, projected amount and posting receipt.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No receipt inference from posted journal

# Integration

~~~text
Scoped BenefitCut, projected amount and posting receipt
   ↓
Keep reported benefit and Ledger status disjoint
   ↓
Authorized accounting reconciliation review
~~~

# Scalability

Page indexed accounting reconciliation records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior accounting reconciliation status and immutable history.

# Serialization

Versioned scope, BenefitCut, projected amount and posting receipt, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 60 approved,40 observed,20 unpaid.
