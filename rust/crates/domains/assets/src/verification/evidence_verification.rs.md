<!-- Require correct proof for requested milestone; planned design only, no implementation claimed. -->

# Ownership

This file owns require correct proof for requested milestone for EvidenceRef, requested fact kind and scope.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No interchange of acceptance and posting proof

# Integration

~~~text
Scoped EvidenceRef, requested fact kind and scope
   ↓
Require correct proof for requested milestone
   ↓
Authorized evidence verification view
~~~

# Scalability

Use bounded pages and a scoped evidence verification index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original evidence verification unchanged.

# Serialization

Versioned scope, EvidenceRef, requested fact kind and scope, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Assessment qualifies asset presence but not Ledger effect.
