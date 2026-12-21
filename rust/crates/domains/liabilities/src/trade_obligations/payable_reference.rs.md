<!-- Distinguish payable evidence from original accrual; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish payable evidence from original accrual for InvoiceId, AccrualRef and SupplierScope.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Payable link never duplicates whole underlying obligation

# Integration

~~~text
Scoped InvoiceId, AccrualRef and SupplierScope
   ↓
Distinguish payable evidence from original accrual
   ↓
Authorized payable reference view
~~~

# Scalability

Page scoped payable reference with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior payable reference and scoped history.

# Serialization

Versioned scope, InvoiceId, AccrualRef and SupplierScope, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD80 alongside prior USD100 leaves USD20 unbilled.
