<!-- Version classes within exact obligation scope; planned design only, no implementation claimed. -->

# Ownership

This file owns version classes within exact obligation scope for TaxonomyEdition, liability class and supporting policy.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Labels do not qualify recognition or change obligation facts

# Integration

~~~text
Scoped TaxonomyEdition, liability class and supporting policy
   ↓
Version classes within exact obligation scope
   ↓
Authorized taxonomy review
~~~

# Scalability

Index scoped taxonomy at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior taxonomy and history.

# Serialization

Versioned scope, TaxonomyEdition, liability class and supporting policy, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Wrong foreign scope confirmation remains rejected.
