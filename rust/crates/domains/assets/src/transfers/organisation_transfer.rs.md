<!-- Retain organisation-specific identity; planned design only, no implementation claimed. -->

# Ownership

This file owns retain organisation-specific identity for SourceOrgRef, target context and evidence status.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Association requires explicit source; no automatic ownership change

# Integration

~~~text
Scoped SourceOrgRef, target context and evidence status
   ↓
Retain organisation-specific identity
   ↓
Authorized organisation transfer review
~~~

# Scalability

Page scoped organisation transfer under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous organisation transfer unchanged.

# Serialization

Versioned scope, SourceOrgRef, target context and evidence status, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Same serial across organisations does not merge assets.
