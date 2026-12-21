<!-- Conserve eligible restricted allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve eligible restricted allocation for FundCut, permitted programme and exact commitment receipts.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No eligible headroom from other purpose or duplicate receipts

# Integration

~~~text
Scoped FundCut, permitted programme and exact commitment receipts
   ↓
Conserve eligible restricted allocation
   ↓
Authorized invariants review
~~~

# Scalability

Index scoped invariants at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior invariants unchanged.

# Serialization

Versioned scope, FundCut, permitted programme and exact commitment receipts, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** USD100 less USD70 leaves USD30 solely for programme A.
