<!-- Link approved measurement input to scope; planned design only, no implementation claimed. -->

# Ownership

This file owns link approved measurement input to scope for DiscountBasis, TermsEdition and policy proof.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Unexpected or missing basis blocks new qualification, not reads

# Integration

~~~text
Scoped DiscountBasis, TermsEdition and policy proof
   ↓
Link approved measurement input to scope
   ↓
Authorized discount rate reference view
~~~

# Scalability

Use bounded pages and a scoped discount rate reference index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original discount rate reference unchanged.

# Serialization

Versioned scope, DiscountBasis, TermsEdition and policy proof, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Unauthorised revision removes no old liability view.
