<!-- Check member or supplier identity per imported row; planned design only, no implementation claimed. -->

# Ownership

This file owns check member or supplier identity per imported row for LegacySourceCut, mapping keys and immutable evidence ref.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Aggregate agreement never proves canonical owner identity

# Integration

~~~text
Scoped LegacySourceCut, mapping keys and immutable evidence ref
   ↓
Check member or supplier identity per imported row
   ↓
Authorized historical import review
~~~

# Scalability

Index scoped historical import at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior historical import and history.

# Serialization

Versioned scope, LegacySourceCut, mapping keys and immutable evidence ref, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** One wrong supplier in equal-total import blocks cutover.
