<!-- Freeze scoped receipt allocation snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze scoped receipt allocation snapshot for PhysicalReceiptId, approved evidence cut and source linkage.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Allocation projection not Ledger posting

# Integration

~~~text
Scoped PhysicalReceiptId, approved evidence cut and source linkage
   ↓
Freeze scoped receipt allocation snapshot
   ↓
Authorized allocation snapshot review
~~~

# Scalability

Page indexed scoped allocation snapshot records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior allocation snapshot unchanged.

# Serialization

Versioned scope, PhysicalReceiptId, approved evidence cut and source linkage, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD30 allocated evidence still shows recognition pending.
