<!-- Import verified historical lot basis only; planned design only, no implementation claimed. -->

# Ownership

This file owns import verified historical lot basis only for OpeningCut, lot map and exact amounts.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Cannot overwrite prior layer records on mismatched mapping

# Integration

~~~text
Scoped OpeningCut, lot map and exact amounts
   ↓
Import verified historical lot basis only
   ↓
Authorized opening inventory review
~~~

# Scalability

Index scoped opening inventory at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior opening inventory and history.

# Serialization

Versioned scope, OpeningCut, lot map and exact amounts, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Identical amounts with switched lots rejected.
