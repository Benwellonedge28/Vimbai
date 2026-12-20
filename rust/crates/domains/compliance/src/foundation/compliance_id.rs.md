<!-- Preserve case identity across retries; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve case identity across retries for CaseOpId and semantic digest.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Same count does not certify changed lineage

# Integration

~~~text
Scoped CaseOpId and semantic digest
   ↓
Preserve case identity across retries
   ↓
Authorized compliance id review
~~~

# Scalability

Page indexed compliance id records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior compliance id status and immutable history.

# Serialization

Versioned scope, CaseOpId and semantic digest, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Original committed response recovered once.
