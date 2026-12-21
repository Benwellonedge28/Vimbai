<!-- Capture proposed lease evidence-only inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns capture proposed lease evidence-only inputs for LeaseTermsCut, scope and measurement qualifiers.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Asset, liability and Ledger confirmations are separate

# Integration

~~~text
Scoped LeaseTermsCut, scope and measurement qualifiers
   ↓
Capture proposed lease evidence-only inputs
   ↓
Authorized recognition inputs review
~~~

# Scalability

Index scoped recognition inputs at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior recognition inputs and history.

# Serialization

Versioned scope, LeaseTermsCut, scope and measurement qualifiers, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Original approved basis 1000 remains until owner decision.
