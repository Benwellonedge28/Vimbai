<!-- Version qualified interest schedule inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns version qualified interest schedule inputs for InterestTermsRef, schedule dates and rate basis.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Missing terms cannot use default estimated policy

# Integration

~~~text
Scoped InterestTermsRef, schedule dates and rate basis
   ↓
Version qualified interest schedule inputs
   ↓
Authorized interest schedule view
~~~

# Scalability

Use bounded pages and a scoped interest schedule index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original interest schedule unchanged.

# Serialization

Versioned scope, InterestTermsRef, schedule dates and rate basis, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Unknown basis remains unavailable without changing verified schedule.
