<!-- Show pledges and confirmed receipts separately; planned design only, no implementation claimed. -->

# Ownership

This file owns show pledges and confirmed receipts separately for PledgeCut, eligible receipt and audience scope.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Receipt evidence required before confirming contributed value

# Integration

~~~text
Scoped PledgeCut, eligible receipt and audience scope
   ↓
Show pledges and confirmed receipts separately
   ↓
Authorized donor contribution report review
~~~

# Scalability

Index scoped donor contribution report by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous donor contribution report state.

# Serialization

Versioned scope, PledgeCut, eligible receipt and audience scope, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** USD100 pledged USD30 confirmed USD70 outstanding.
