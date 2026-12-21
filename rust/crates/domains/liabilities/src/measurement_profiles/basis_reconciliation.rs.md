<!-- Compare measurements on compatible basis; planned design only, no implementation claimed. -->

# Ownership

This file owns compare measurements on compatible basis for Original and successor basis refs with explicit term cutoff.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Implied equal amounts do not prove equivalent basis

# Integration

~~~text
Scoped Original and successor basis refs with explicit term cutoff
   ↓
Compare measurements on compatible basis
   ↓
Authorized basis reconciliation view
~~~

# Scalability

Use bounded pages and a scoped basis reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original basis reconciliation unchanged.

# Serialization

Versioned scope, Original and successor basis refs with explicit term cutoff, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD1000 and USD700 retained with separately qualified source.
