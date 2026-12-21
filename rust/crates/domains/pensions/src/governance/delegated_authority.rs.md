<!-- Recheck delegated reporting authority; planned design only, no implementation claimed. -->

# Ownership

This file owns recheck delegated reporting authority for DelegateRef, ScopeId and active permission revision.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

No reuse of prior auth after revocation

# Integration

~~~text
Scoped DelegateRef, ScopeId and active permission revision
   ↓
Recheck delegated reporting authority
   ↓
Authorized delegated authority review
~~~

# Scalability

Use indexed scoped delegated authority reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior delegated authority and history.

# Serialization

Versioned scope, DelegateRef, ScopeId and active permission revision, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Report generation records old grant but delivery refuses.
