<!-- Distinguish explicit probability evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish explicit probability evidence for AssessmentRevision and typed evidence value.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Unknown/false/true remain distinct and need Accounting decision

# Integration

~~~text
Scoped AssessmentRevision and typed evidence value
   ↓
Distinguish explicit probability evidence
   ↓
Authorized recognition assessment view
~~~

# Scalability

Index scoped recognition assessment and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous recognition assessment unchanged.

# Serialization

Versioned scope, AssessmentRevision and typed evidence value, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Missing or malformed cannot qualify even when old preview says recognized.
