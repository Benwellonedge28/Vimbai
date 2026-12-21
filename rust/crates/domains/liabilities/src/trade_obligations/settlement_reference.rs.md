<!-- Retain independently verified obligation cash evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns retain independently verified obligation cash evidence for ObservedReceipt and scoped allocation edges.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No direct move, release or posting implied

# Integration

~~~text
Scoped ObservedReceipt and scoped allocation edges
   ↓
Retain independently verified obligation cash evidence
   ↓
Authorized settlement reference view
~~~

# Scalability

Use bounded pages and a scoped settlement reference index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original settlement reference unchanged.

# Serialization

Versioned scope, ObservedReceipt and scoped allocation edges, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD240 observed remains unapplied until qualifying USD200/40 split.
