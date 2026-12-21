<!-- Preserve independent derecognition decision evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve independent derecognition decision evidence for LiabilityRef, term change and AccountingDecision.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No automatic reduction based on linked asset proof

# Integration

~~~text
Scoped LiabilityRef, term change and AccountingDecision
   ↓
Preserve independent derecognition decision evidence
   ↓
Authorized derecognition review
~~~

# Scalability

Index scoped derecognition at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior derecognition and history.

# Serialization

Versioned scope, LiabilityRef, term change and AccountingDecision, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD300 reduction supports only USD700 candidate.
