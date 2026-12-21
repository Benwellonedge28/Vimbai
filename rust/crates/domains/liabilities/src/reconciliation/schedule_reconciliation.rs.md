<!-- Reconcile installments by original term key; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile installments by original term key for TermsEdition, installment IDs and due dates.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Check stable line evidence and exact amount separately

# Integration

~~~text
Scoped TermsEdition, installment IDs and due dates
   ↓
Reconcile installments by original term key
   ↓
Authorized schedule reconciliation view
~~~

# Scalability

Use bounded pages and a scoped schedule reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original schedule reconciliation unchanged.

# Serialization

Versioned scope, TermsEdition, installment IDs and due dates, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Same USD1000 with dates swapped fails schedule verification.
