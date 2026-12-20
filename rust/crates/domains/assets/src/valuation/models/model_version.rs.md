<!-- Pin a measurement model edition to input record; planned design only, no implementation claimed. -->

# Ownership

This file owns pin a measurement model edition to input record for ModelVersion and original evidence refs.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Later model cannot replace old result provenance

# Integration

~~~text
Scoped ModelVersion and original evidence refs
   ↓
Pin a measurement model edition to input record
   ↓
Authorized model version review
~~~

# Scalability

Index scoped model version at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior model version and history.

# Serialization

Versioned scope, ModelVersion and original evidence refs, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Earlier equal-value components retain original identities.
