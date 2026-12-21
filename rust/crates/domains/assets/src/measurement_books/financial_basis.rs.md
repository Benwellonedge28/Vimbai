<!-- Separate reported basis from Ledger proof; planned design only, no implementation claimed. -->

# Ownership

This file owns separate reported basis from ledger proof for BasisEdition, asset acceptance and journal receipt.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Matching journal wording is not posted evidence

# Integration

~~~text
Scoped BasisEdition, asset acceptance and journal receipt
   ↓
Separate reported basis from Ledger proof
   ↓
Authorized financial basis view
~~~

# Scalability

Use bounded pages and a scoped financial basis index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original financial basis unchanged.

# Serialization

Versioned scope, BasisEdition, asset acceptance and journal receipt, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Accepted asset with no durable proof remains unposted.
