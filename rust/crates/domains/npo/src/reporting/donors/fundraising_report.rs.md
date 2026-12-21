<!-- Show fundraising target and verified receipts independently; planned design only, no implementation claimed. -->

# Ownership

This file owns show fundraising target and verified receipts independently for TargetCut, commitments and qualifying receipts.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Do not total promises as received cash

# Integration

~~~text
Scoped TargetCut, commitments and qualifying receipts
   ↓
Show fundraising target and verified receipts independently
   ↓
Authorized fundraising report review
~~~

# Scalability

Index scoped fundraising report by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous fundraising report state.

# Serialization

Versioned scope, TargetCut, commitments and qualifying receipts, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** USD100 pledge counted separately from USD30 receipt.
