<!-- Scope member label by owning scheme; planned design only, no implementation claimed. -->

# Ownership

This file owns scope member label by owning scheme for SchemeId, internal MemberId and external alias.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Label reuse cannot rewrite historical member mappings

# Integration

~~~text
Scoped SchemeId, internal MemberId and external alias
   ↓
Scope member label by owning scheme
   ↓
Authorized membership number review
~~~

# Scalability

Use indexed scoped membership number reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior membership number and history.

# Serialization

Versioned scope, SchemeId, internal MemberId and external alias, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Records sharing alias across schemes stay distinct.
