<!-- Reconcile covered principal separate from charges; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile covered principal separate from charges for DebtCut, observed cash and scoped allocation evidence.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Never treat entire cash movement as principal

# Integration

~~~text
Scoped DebtCut, observed cash and scoped allocation evidence
   ↓
Reconcile covered principal separate from charges
   ↓
Authorized debt reconciliation view
~~~

# Scalability

Use bounded pages and a scoped debt reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original debt reconciliation unchanged.

# Serialization

Versioned scope, DebtCut, observed cash and scoped allocation evidence, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD800 principal and USD30 charge balances separately.
