<!-- Validate a scoped category assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns validate a scoped category assignment for TaxonomyCut, CandidateClass and legal basis reference.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Reject ambiguous category without changing register

# Integration

~~~text
Scoped TaxonomyCut, CandidateClass and legal basis reference
   ↓
Validate a scoped category assignment
   ↓
Authorized validation view
~~~

# Scalability

Index scoped validation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous validation unchanged.

# Serialization

Versioned scope, TaxonomyCut, CandidateClass and legal basis reference, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Imported label without class ID is unresolved, not owned.
