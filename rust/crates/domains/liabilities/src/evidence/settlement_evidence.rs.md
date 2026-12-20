<!-- Scope verified cash observations to exact recipient; planned design only, no implementation claimed. -->

# Ownership

This file owns scope verified cash observations to exact recipient for ReceiptId, owner, currency and recipient proof.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Same amount for different Book or recipient is not a match

# Integration

~~~text
Scoped ReceiptId, owner, currency and recipient proof
   ↓
Scope verified cash observations to exact recipient
   ↓
Authorized settlement evidence view
~~~

# Scalability

Use bounded pages and a scoped settlement evidence index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original settlement evidence unchanged.

# Serialization

Versioned scope, ReceiptId, owner, currency and recipient proof, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Changing currency on original receipt results in conflict.
