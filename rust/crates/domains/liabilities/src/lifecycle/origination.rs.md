<!-- Capture originating terms without recognizing immediately; planned design only, no implementation claimed. -->

# Ownership

This file owns capture originating terms without recognizing immediately for OriginationRef, ScopeId and contract revision.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Initial concept does not prove Accounting conclusion

# Integration

~~~text
Scoped OriginationRef, ScopeId and contract revision
   ↓
Capture originating terms without recognizing immediately
   ↓
Authorized origination review
~~~

# Scalability

Index scoped origination at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior origination and history.

# Serialization

Versioned scope, OriginationRef, ScopeId and contract revision, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Two verified source obligations remain separate and recognition distinct.
