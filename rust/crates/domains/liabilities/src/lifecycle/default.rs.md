<!-- Keep dates and candidate state independently documented; planned design only, no implementation claimed. -->

# Ownership

This file owns keep dates and candidate state independently documented for TermsRevision, DueDate and dated status evidence.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No default inferred from monthly projections

# Integration

~~~text
Scoped TermsRevision, DueDate and dated status evidence
   ↓
Keep dates and candidate state independently documented
   ↓
Authorized default review
~~~

# Scalability

Index scoped default at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior default and history.

# Serialization

Versioned scope, TermsRevision, DueDate and dated status evidence, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Irregular due schedule preserves original timing.
