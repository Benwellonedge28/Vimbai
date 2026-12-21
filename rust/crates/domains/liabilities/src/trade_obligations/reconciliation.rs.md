<!-- Reconcile billed versus unbilled same obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile billed versus unbilled same obligation for AcceptedServiceRef, invoice and accrual scope.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Billed amount never creates another full obligation

# Integration

~~~text
Scoped AcceptedServiceRef, invoice and accrual scope
   ↓
Reconcile billed versus unbilled same obligation
   ↓
Authorized reconciliation view
~~~

# Scalability

Use bounded pages and a scoped reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original reconciliation unchanged.

# Serialization

Versioned scope, AcceptedServiceRef, invoice and accrual scope, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 qualified total remains USD20 unbilled plus USD80 invoiced.
