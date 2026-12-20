<!-- Preserve superseded accrual estimate; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve superseded accrual estimate for OriginalAccrualCut, revised evidence and revision approval.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No rewrite of posted historical basis or duplicate total

# Integration

~~~text
Scoped OriginalAccrualCut, revised evidence and revision approval
   ↓
Preserve superseded accrual estimate
   ↓
Authorized estimate revision view
~~~

# Scalability

Page scoped estimate revision with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior estimate revision and scoped history.

# Serialization

Versioned scope, OriginalAccrualCut, revised evidence and revision approval, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Original USD100 persists with USD80 linked invoice on new view.
